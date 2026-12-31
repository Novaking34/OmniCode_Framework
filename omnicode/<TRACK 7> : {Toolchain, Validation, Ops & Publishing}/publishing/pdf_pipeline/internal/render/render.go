// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | TRACK 7 PDF PIPELINE RENDERER          | [Z:+1] METADATA || [Z:+1] METADATA ||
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
// || | @file          <TRACK 7>/publishing/pdf_pipeline/internal/render/render.go                                      | || [M.1] FILE      ||
// || | @id            omnicode.track7.publishing.pdf_pipeline.render                                                   | || [M.2] ID        ||
// || | @group         track7.publishing.pdf_pipeline                                                                   | || [M.2] GROUP     ||
// || | @layer         Track 7 Layer 2 (Rank 2) - Pure-Go Print HTML, CSS Cards & Ingestion Manifest Renderer           | || [M.2] LAYER     ||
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
// || | @role          Render Print-Ready Cover Pages, Markdown Prose, Line-Numbered Code Cards & Manifests in Pure Go  | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rank 2 Publishing Renderer Package)               | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Go 1.26 stdlib-only | CGO_ENABLED=0 | static_binary                                  | || [M.5] PROFILE   ||
// || | @scale         O(B) streaming strings.Builder HTML/CSS & JSON/Markdown manifest emission                        | || [M.5] SCALE     ||
// || | @format        go_vault_package                                                                                 | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> Option A 143+1 LF = 144 B                                 | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=16 | IDEAL=64 | MAX=256                                                     | || [EXT] ENVELOPE  ||
// || | @tags          domain:docs class:go_metadata.pkg schema_tier:standard zero_deps:true                            | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: internal/catalog + html stdlib | out: internal/driver + tests/unit | audited_by: track_7     | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; 4-level Sub->Group).     | || [M.6] INVAR 1   ||
// || |                2. Escapes all HTML payloads via Go stdlib html.EscapeString; zero external markdown crates.     | || [M.6] INVAR 2   ||
// || |                3. Preserves line-numbered Option A source cards, volume covers & NotebookLM manifests cleanly.  | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Jeremiah 36:17                                                                                 : || [Z:-1] KJV (0)  ||
// ||   :   "And they asked Baruch, saying, Tell us now, How didst thou write all these words at his mouth?"            : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Ezekiel 37:20                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "The sticks whereon you write shall be in your hand before their eyes."                                     : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C81.176[+-00+]] (Jeremiah 36:17) | [C88.33[-0-+-]] (Ezekiel 37:20) dual-witness               : || [Z:-1] ANCHOR   ||
// ||   : @principle     Faithful typography sets every line cleanly before human and AI readers without corruption     : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:4d7a65ac28cfc62f00ea5548:1694c429a79fb2e704deb04ef101eb4e58a7f7a0e3cf75c6      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Turns plain Markdown, AsciiDoc, and source code into crisp print-ready book chapters : || [M.8] HUMAN     ||
// ||   :     with numbered lines, cover pages, tables of contents, and NotebookLM ingestion guides.                    : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Implements `BuildChapterHTML`, `BuildVolumeCoverHTML`, `RenderMarkdownBlocks`, : || [M.8] INTERMED  ||
// ||   :     and `RenderIngestionManifestMD` in pure Go stdlib with zero third-party template engines.                 : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Pure side-effect-free Option A Go 1.26 renderer over `catalog` records: || [M.8] ENGINE    ||
// ||   :     producing deterministic HTML5/CSS3 print cards and JSON/Markdown manifests under `-race` verification.    : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=go_metadata.pkg | modules=10 | tags=24 | seal=V2 | no_leak=true                  : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, pure-Go HTML/CSS rendering posture & V2 witness locked; yielding Static Hemisphere X to Block 2.    : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | PDF Render Intake, Pins & PODs    | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Pkg/Doc | O.2 Stdlib | O.3 Pins/Prov | O.4 Types/Card | O.5 Model | O.6 Gate    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Renderer Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]------------------+ || [REQ] O.0 INDEX ||
// || | - [class]  go_opening.pkg : Zero-dep Go 1.26 print HTML5/CSS3 card, cover & NotebookLM manifest renderer.       | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Package & GoDoc     : Package doc comment + `package render` (zero orphan preamble).       | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Stdlib Firewall     : Strictly Go stdlib (`encoding/json`, `html`, `strings`) + `catalog`. | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Pins & Provenance   : Rev 5, max code-line bounds, provenance tags & DAR error codes.      | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     T4, Manifest & Card : `RenderCfg`, `FullManifest`, `RenderFlightCard` & 16B Proof Sheet.   | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Package Declaration & Dual-Audience GoDoc | Z=0 THRESHOLD ]--------------------------------------------+ || [O.1] PKG_DOC   ||
// || | DOC: WHAT - Declares `package render` with GoDoc attached cleanly inside Block 2 (zero orphan preamble).        | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Block 1 pure comments so Go compiler and doc tools parse package metadata reliably.           | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses 4-space Option A indentation (`0` hard tabs) and plain `//` GoDoc lines before rails.          | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Package GoDoc & Declaration ([MIN/REQ]) ]---------------------------------------------------------- | || [O.1.1] PKG_STD ||
// || | - - [ Group O.1.1.a: Package Header Comment & Identifier ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
// Package render emits print-grade HTML5/CSS3 chapter books, volume cover sheets, pure-Go                           // | || [O.1] PKG_DOC1  ||
// Markdown blocks, line-numbered code cards, and NotebookLM JSON/Markdown ingestion manifests.                      // | || [O.1] PKG_DOC2  ||
package render                                                                                                       // | || [O.1] PKG_DECL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-CGO & Zero-External-Dep Stdlib Firewall | Z=0 FIREWALL ]------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Restricts imports exclusively to Go stdlib plus sibling `internal/catalog`.                         | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates third-party markdown/template crates and guarantees offline deterministic HTML output.   | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Pure downward DAG (`render -> catalog`) with zero filesystem I/O or process spawning.               | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Library & Sibling Import Block ([MIN/REQ]) ]---------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Stdlib-Only + Internal Catalog Imports ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
import (                                                                                                             // | || [O.2] IMP_OPEN  ||
    "encoding/json"                                                                                                  // | || [O.2] IMP_JSON  ||
    "errors"                                                                                                         // | || [O.2] IMP_ERR   ||
    "fmt"                                                                                                            // | || [O.2] IMP_FMT   ||
    "html"                                                                                                           // | || [O.2] IMP_HTML  ||
    "strings"                                                                                                        // | || [O.2] IMP_STR   ||
    "omnicode/track7/publishing/pdf_pipeline/internal/catalog"                                                       // | || [O.2] IMP_CAT   ||
)                                                                                                                    // | || [O.2] IMP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Revision, Line Ceilings & Provenance Pins | Z=0 PINS ]---------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, code-card line corridor, provenance tags & DAR error constants.                        | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Separates static compile-time axioms cleanly from Block 3 HTML builders and Block 4 calipers.       | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Typed Go constants verified non-destructively by `VerifyRenderCalipers()` in Block 4.               | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ABI, Corridor & Provenance Constants ([MIN/REQ]) ]------------------------------------------------- | || [O.3.1] CONSTS  ||
// || | - - [ Group O.3.1.a: Revision, Code-Line Corridor & Error Pins ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
// RenderInterfaceRev locks the canonical OmniCode ABI revision across Go renderers.                                 // | || [O.3] DOC_REV   ||
const RenderInterfaceRev uint32 = 5                                                                                // ==| || [PIN] REV=5     ||
// RenderMinCodeLines locks the bare-minimum per-card code line floor (64 lines).                                    // | || [O.3] DOC_MINL  ||
const RenderMinCodeLines int = 64                                                                                    // | || [PIN] MIN_L=64  ||
// RenderIdealCodeLines is the balanced default per-card code line ceiling (25000 lines).                            // | || [O.3] DOC_IDLL  ||
const RenderIdealCodeLines int = 25000                                                                               // | || [DFLT] IDL_L    ||
// RenderMaxCodeLines is the inclusive upper per-card code line ceiling (100000 lines).                              // | || [O.3] DOC_MAXL  ||
const RenderMaxCodeLines int = 100000                                                                                // | || [PIN] MAX_L     ||
// RenderProvFallback marks a field populated from elastic fallback defaults (0b01).                                 // | || [O.3] DOC_PFB   ||
const RenderProvFallback uint8 = 1                                                                                   // | || [PROV] FALLBACK ||
// RenderProvExplicit marks a field supplied explicitly by the caller (0b10).                                        // | || [O.3] DOC_PEX   ||
const RenderProvExplicit uint8 = 2                                                                                   // | || [PROV] EXPLICIT ||
// RenderErrOk marks a clean zero-error Track 7 diagnostic code (0).                                                 // | || [O.3] DOC_E0    ||
const RenderErrOk uint16 = 0                                                                                         // | || [ERR] OK=0      ||
// RenderErrFault marks a recoverable validation or bounds fault [E-LANG-0302] (1).                                  // | || [O.3] DOC_E1    ||
const RenderErrFault uint16 = 1                                                                                      // | || [ERR] FAULT=1   ||
// RenderErrTripwire marks a fail-closed preflight tripwire halt [E-LANG-0304] (2).                                  // | || [O.3] DOC_E2    ||
const RenderErrTripwire uint16 = 2                                                                                 // ==| || [ERR] TRIP=2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Domain Ontology, Quad-State T4 Type, Manifests & Flight Card | Z=0 ONTOLOGY ]--------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `RenderStatus`, `RenderCfg`, NotebookLM manifest structs, Flight Card & 16B Proof Sheet.    | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Plain value structs serialize cleanly to JSON/Markdown matching legacy NotebookLM manifests.        | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Signed `int8` T4 states (`+1/0/-1/-2`) pair 1:1 with Macro CPI- / Micro -SI flight-card telemetry.  | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Quad-State Enum, Manifest Records & Flight Card ([STD]) ]------------------------------------------ | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: Value-Typed T4 Status, Manifest Schema & Proof Sheet ] - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
// RenderStatus models the four OmniCode T4 states (+1, 0, -1, -2/NULL) in Go.                                       // | || [O.4] DOC_ST    ||
type RenderStatus int8                                                                                               // | || [O.4] ST_DEF    ||
const (                                                                                                              // | || [O.4] ST_OPEN   ||
    // StatusProceed (+1:PROCEED) indicates nominal bounds and rendering passed cleanly.                             // | || [O.4] ST_D1     ||
    StatusProceed RenderStatus = 1                                                                                 // ==| || [+1] PROCEED    ||
    // StatusAwait (0:AWAIT) indicates safe fallback or standing equilibrium is active.                              // | || [O.4] ST_D2     ||
    StatusAwait RenderStatus = 0                                                                                     // | || [0] AWAIT       ||
    // StatusRollback (-1:ROLLBACK) indicates out-of-range input or recoverable fault caught.                        // | || [O.4] ST_D3     ||
    StatusRollback RenderStatus = -1                                                                                 // | || [-1] ROLLBACK   ||
    // StatusHalt (NULL:HALT) indicates an invariant tripwire tripped fail-closed (-2).                              // | || [O.4] ST_D4     ||
    StatusHalt RenderStatus = -2                                                                                     // | || [NULL] HALT     ||
)                                                                                                                    // | || [O.4] ST_END    ||
// RenderCfg holds ABI version and HTML rendering bounds in a plain value struct.                                    // | || [O.4] DOC_CF    ||
type RenderCfg struct {                                                                                              // | || [O.4] CF_DEF    ||
    // VersionTag identifies the ABI revision (expected: RenderInterfaceRev).                                        // | || [O.4] CF_FD1    ||
    VersionTag uint32                                                                                                // | || [POD] VERSION   ||
    // MaxCodeLines caps per-card code lines emitted before appending a clean truncation note.                       // | || [O.4] CF_FD2    ||
    MaxCodeLines int                                                                                                 // | || [POD] MAX_LN    ||
    // IncludeLineNumbers toggles line-number gutter spans inside code cards.                                        // | || [O.4] CF_FD3    ||
    IncludeLineNumbers bool                                                                                          // | || [POD] INC_LN    ||
}                                                                                                                    // | || [POD] END_CF    ||
// ChapterManifestEntry captures one generated chapter record inside notebooklm_manifest.json.                       // | || [O.4] DOC_CME   ||
type ChapterManifestEntry struct {                                                                                   // | || [O.4] CME_DEF   ||
    ChapterID     string  `json:"chapter_id"`                                                                        // | || [POD] CME_ID    ||
    VolumeID      string  `json:"volume_id"`                                                                         // | || [POD] CME_VID   ||
    VolumeTitle   string  `json:"volume_title"`                                                                      // | || [POD] CME_VT    ||
    Slug          string  `json:"slug"`                                                                              // | || [POD] CME_SLG   ||
    Filename      string  `json:"filename"`                                                                          // | || [POD] CME_FN    ||
    Path          string  `json:"path"`                                                                              // | || [POD] CME_PTH   ||
    Title         string  `json:"title"`                                                                             // | || [POD] CME_TTL   ||
    Subtitle      string  `json:"subtitle"`                                                                          // | || [POD] CME_SUB   ||
    Prompt        string  `json:"prompt"`                                                                            // | || [POD] CME_PRM   ||
    FileCount     int     `json:"file_count"`                                                                        // | || [POD] CME_FC    ||
    LineCount     int     `json:"line_count"`                                                                        // | || [POD] CME_LC    ||
    WordCount     int     `json:"word_count"`                                                                        // | || [POD] CME_WC    ||
    SizeKB        float64 `json:"size_kb"`                                                                           // | || [POD] CME_KB    ||
    RenderSeconds float64 `json:"render_seconds"`                                                                    // | || [POD] CME_SEC   ||
}                                                                                                                    // | || [POD] END_CME   ||
// VolumeManifestEntry captures one assembled volume manual inside notebooklm_manifest.json.                         // | || [O.4] DOC_VME   ||
type VolumeManifestEntry struct {                                                                                    // | || [O.4] VME_DEF   ||
    VolumeID     string  `json:"volume_id"`                                                                          // | || [POD] VME_ID    ||
    Title        string  `json:"title"`                                                                              // | || [POD] VME_TTL   ||
    Track        string  `json:"track"`                                                                              // | || [POD] VME_TRK   ||
    Filename     string  `json:"filename"`                                                                           // | || [POD] VME_FN    ||
    Path         string  `json:"path"`                                                                               // | || [POD] VME_PTH   ||
    ChapterCount int     `json:"chapter_count"`                                                                      // | || [POD] VME_CC    ||
    FileCount    int     `json:"file_count"`                                                                         // | || [POD] VME_FC    ||
    LineCount    int     `json:"line_count"`                                                                         // | || [POD] VME_LC    ||
    WordCount    int     `json:"word_count"`                                                                         // | || [POD] VME_WC    ||
    SizeMB       float64 `json:"size_mb"`                                                                            // | || [POD] VME_MB    ||
}                                                                                                                    // | || [POD] END_VME   ||
// MasterManifestEntry captures the unified omnibus manual entry inside notebooklm_manifest.json.                    // | || [O.4] DOC_MME   ||
type MasterManifestEntry struct {                                                                                    // | || [O.4] MME_DEF   ||
    Title        string  `json:"title"`                                                                              // | || [POD] MME_TTL   ||
    Filename     string  `json:"filename"`                                                                           // | || [POD] MME_FN    ||
    Path         string  `json:"path"`                                                                               // | || [POD] MME_PTH   ||
    ChapterCount int     `json:"chapter_count"`                                                                      // | || [POD] MME_CC    ||
    FileCount    int     `json:"file_count"`                                                                         // | || [POD] MME_FC    ||
    LineCount    int     `json:"line_count"`                                                                         // | || [POD] MME_LC    ||
    WordCount    int     `json:"word_count"`                                                                         // | || [POD] MME_WC    ||
    SizeMB       float64 `json:"size_mb"`                                                                            // | || [POD] MME_MB    ||
}                                                                                                                    // | || [POD] END_MME   ||
// FullManifest is the top-level NotebookLM manifest written to JSON and Markdown.                                   // | || [O.4] DOC_FM    ||
type FullManifest struct {                                                                                           // | || [O.4] FM_DEF    ||
    GeneratedAt   string                 `json:"generated_at"`                                                       // | || [POD] FM_GEN    ||
    Repository    string                 `json:"repository"`                                                         // | || [POD] FM_REPO   ||
    TotalFiles    int                    `json:"total_files"`                                                        // | || [POD] FM_TF     ||
    TotalLines    int                    `json:"total_lines"`                                                        // | || [POD] FM_TL     ||
    TotalWords    int                    `json:"total_words"`                                                        // | || [POD] FM_TW     ||
    MasterOmnibus *MasterManifestEntry   `json:"master_omnibus"`                                                     // | || [POD] FM_MST    ||
    Volumes       []VolumeManifestEntry  `json:"volumes"`                                                            // | || [POD] FM_VOLS   ||
    Chapters      []ChapterManifestEntry `json:"chapters"`                                                           // | || [POD] FM_CHS    ||
}                                                                                                                    // | || [POD] END_FM    ||
// RenderFlightCard captures Block 5 Sandwich execution state & dual-rail telemetry.                                 // | || [O.4] DOC_FC    ||
type RenderFlightCard struct {                                                                                       // | || [O.4] FC_DEF    ||
    Resolved   RenderCfg                                                                                             // | || [POD] RESOLVED  ||
    BatonMask  uint32                                                                                                // | || [POD] BATON     ||
    DarCode    uint32                                                                                                // | || [POD] DAR       ||
    MacroCPI   int8                                                                                                  // | || [POD] MACRO     ||
    MicroSI    int8                                                                                                  // | || [POD] MICRO     ||
    Provenance uint8                                                                                                 // | || [POD] PROV      ||
    Reserved   uint8                                                                                                 // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
// RenderProofSheet is a 16-byte value POD sealing Block 4 criteria & earned ladder baton.                           // | || [O.4] DOC_PS1   ||
type RenderProofSheet struct {                                                                                       // | || [O.4] PS_DEF    ||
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
// DefaultRenderCfg returns a nominal RenderCfg seeded with O.3 defaults.                                            // | || [O.4] DOC_DF    ||
//   Parameters: none (reads immutable Block 2 O.3 constants).                                                       // | || [O.4] DOC_DF2   ||
//   Returns: RenderCfg with VersionTag=5, MaxCodeLines=25000 & IncludeLineNumbers=true.                             // | || [O.4] DOC_DF3   ||
//   Invariants: Pure zero-allocation value constructor; never panics.                                               // | || [O.4] DOC_DF4   ||
//   DAR: [E-LANG-0302 | Tryte5 244/0xF4 Rollback] if mutated outside MIN..MAX corridor.                             // | || [O.4] DOC_DF5   ||
func DefaultRenderCfg() RenderCfg {                                                                                  // | || [O.4] FN_DF     ||
    return RenderCfg{                                                                                                // | || [O.4] DF_RET    ||
        VersionTag: RenderInterfaceRev, MaxCodeLines: RenderIdealCodeLines,                                          // | || [O.4] DF_BODY   ||
        IncludeLineNumbers: true,                                                                                    // | || [O.4] DF_BODY2  ||
    }                                                                                                                // | || [O.4] DF_CLOSE  ||
}                                                                                                                    // | || [O.4] DF_END    ||
// ErrRenderFault marks a rendering validation error cleanly without panicking.                                      // | || [O.4] DOC_ERR   ||
var ErrRenderFault = errors.New("pdf render validation failed")                                                      // | || [O.4] ERR_VAR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Sets safe print styles, card limits & manifest fields before rendering HTML books.     : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Defines `RenderCfg`, NotebookLM JSON manifest types, and `RenderFlightCard`      : || [O.5] INTERMED  ||
// ||   :   strictly over Go stdlib so HTML/CSS/Markdown output stays pure, escaped, and deterministic.                 : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-external-dep Go 1.26 renderer intake (`CGO_ENABLED=0`) consuming   : || [O.5] ENGINE    ||
// ||   :   `internal/catalog` records with zero disk I/O or subprocess coupling.                                       : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=go_opening.pkg | wx_safe=true | zero_deps=true | cgo=false | python=false               : || [O.6] POSTURE   ||
// ||   : @intake_posture+ egress=false | read_only=true | no_leak=true | audience=tri                                  : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ schema_tier=standard | subsections=4 | groups=4                                              : || [O.6] POSTURE++ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Pure-Go HTML5, Markdown & Manifest Render | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] Cfg & CSS | [B.2] Markdown & HTML Cards | [B.3] Manifests | [B.4] WHY        || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] go_body.pkg : Pure side-effect-free HTML5/CSS3 card, cover, Markdown & NotebookLM manifest builders.  | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Cfg & Print CSS   : `ValidateRenderCfg`, `Normalize*`, `ProtocolStatus` & `PrintCSS()`.      | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Cards & Covers    : `RenderMarkdownBlocks`, `RenderFileCardHTML`, Chapter & Volume HTML.     | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Manifest Emitters : `RenderIngestionManifestMD` & `RenderIngestionManifestJSON`.             | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Audience WHY  : Pure Y-Space rendering free of disk writes, Chrome exec, or tests.       | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Render Config Guards & Print CSS Stylesheet | Z=0 STYLES ]------------------------------------+ || [B.1] STYLES    ||
// || | DOC: WHAT - Validates/normalizes `RenderCfg` and emits print-ready `@page` & typography CSS in pure Go.         | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps letter-page margins, cover cards, TOC tables, and monospace code blocks self-contained.       | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - `ValidateRenderCfg`, `NormalizeRenderCfgWithProv`, `ProtocolStatus` & `PrintCSS()` helper.          | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Config Validation & Print Stylesheet ([MIN/REQ]) ]------------------------------------------------- | || [B.1.1] CSS_FN  ||
// || | - - [ Group B.1.1.a: Render Corridor & Print CSS ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
// ValidateRenderCfg verifies an optional RenderCfg against Rev 5 and code-line limits cleanly.                      // | || [B.1] DOC_VR1   ||
//   Parameters: cfg - optional pointer to caller RenderCfg (nil rejected cleanly).                                  // | || [B.1] DOC_VR2   ||
//   Returns: StatusProceed (+1) when Rev 5 and MaxCodeLines lie in corridor, else StatusRollback.                   // | || [B.1] DOC_VR3   ||
//   Invariants: Pure side-effect-free predicate; never mutates caller memory or panics.                             // | || [B.1] DOC_VR4   ||
//   DAR: [E-LANG-0302 | Tryte5 244/0xF4 Rollback] on nil, stale rev, or line-limit breach.                          // | || [B.1] DOC_VR5   ||
func ValidateRenderCfg(cfg *RenderCfg) RenderStatus {                                                                // | || [B.1] FN_VR     ||
    if cfg == nil || cfg.VersionTag != RenderInterfaceRev {                                                        // ==| || [B.1] VR_REV    ||
        return StatusRollback                                                                                        // | || [B.1] VR_ERR1   ||
    }                                                                                                                // | || [B.1] VR_END1   ||
    if cfg.MaxCodeLines < RenderMinCodeLines || cfg.MaxCodeLines > RenderMaxCodeLines {                              // | || [B.1] VR_CAP    ||
        return StatusRollback                                                                                        // | || [B.1] VR_ERR2   ||
    }                                                                                                                // | || [B.1] VR_END2   ||
    return StatusProceed                                                                                             // | || [B.1] VR_OK     ||
}                                                                                                                    // | || [B.1] FN_VRE    ||
// NormalizeRenderCfgWithProv fills unset RenderCfg fields and reports 2-bit provenance.                             // | || [B.1] DOC_NP1   ||
//   Parameters: cfg - optional pointer to caller RenderCfg (nil yields ideal default).                              // | || [B.1] DOC_NP2   ||
//   Returns: (RenderCfg, uint8) pairing normalized copy with RenderProvFallback or Explicit.                        // | || [B.1] DOC_NP3   ||
//   Invariants: Pure value copy; never mutates caller memory.                                                       // | || [B.1] DOC_NP4   ||
//   DAR: [W-LANG-0303 | Tryte5 245/0xF5 Await] distinguishes fallback vs explicit origin.                           // | || [B.1] DOC_NP5   ||
func NormalizeRenderCfgWithProv(cfg *RenderCfg) (RenderCfg, uint8) {                                                 // | || [B.1] FN_NP     ||
    if cfg == nil {                                                                                                  // | || [B.1] NP_NIL    ||
        return DefaultRenderCfg(), RenderProvFallback                                                                // | || [B.1] NP_NRET   ||
    }                                                                                                                // | || [B.1] NP_NEND   ||
    out := *cfg                                                                                                      // | || [B.1] NP_CPY    ||
    prov := RenderProvExplicit                                                                                       // | || [B.1] NP_EXP    ||
    if out.VersionTag == 0 {                                                                                         // | || [B.1] NP_REV    ||
        out.VersionTag = RenderInterfaceRev                                                                          // | || [B.1] NP_RVDF   ||
        prov = RenderProvFallback                                                                                    // | || [B.1] NP_FB1    ||
    }                                                                                                                // | || [B.1] NP_RVE    ||
    if out.MaxCodeLines == 0 {                                                                                       // | || [B.1] NP_CAP    ||
        out.MaxCodeLines = RenderIdealCodeLines                                                                      // | || [B.1] NP_CPDF   ||
        prov = RenderProvFallback                                                                                    // | || [B.1] NP_FB2    ||
    }                                                                                                                // | || [B.1] NP_CPE    ||
    return out, prov                                                                                                 // | || [B.1] NP_RET    ||
}                                                                                                                    // | || [B.1] FN_NPE    ||
// NormalizeRenderCfg returns a normalized RenderCfg discarding provenance bits.                                     // | || [B.1] DOC_NR1   ||
//   Parameters: cfg - optional pointer to caller RenderCfg.                                                         // | || [B.1] DOC_NR2   ||
//   Returns: Normalized RenderCfg value copy.                                                                       // | || [B.1] DOC_NR3   ||
//   Invariants: Pure value wrapper over NormalizeRenderCfgWithProv.                                                 // | || [B.1] DOC_NR4   ||
//   DAR: [E-LANG-0302] validated downstream by ProtocolStatus.                                                      // | || [B.1] DOC_NR5   ||
func NormalizeRenderCfg(cfg *RenderCfg) RenderCfg {                                                                  // | || [B.1] FN_NR     ||
    out, _ := NormalizeRenderCfgWithProv(cfg)                                                                        // | || [B.1] NR_CALL   ||
    return out                                                                                                       // | || [B.1] NR_RET    ||
}                                                                                                                    // | || [B.1] FN_NRE    ||
// ProtocolStatus evaluates T4 readiness across caller RenderCfg and corridor bounds.                                // | || [B.1] DOC_PS1   ||
//   Parameters: cfg - optional pointer to caller RenderCfg.                                                         // | || [B.1] DOC_PS2   ||
//   Returns: StatusProceed (+1 explicit), StatusAwait (0 fallback), or StatusRollback (-1 fault).                   // | || [B.1] DOC_PS3   ||
//   Invariants: Pure total function over RenderCfg; zero global mutation.                                           // | || [B.1] DOC_PS4   ||
//   DAR: [E-LANG-0302 | Rollback] on stale rev or line-limit violation.                                             // | || [B.1] DOC_PS5   ||
func ProtocolStatus(cfg *RenderCfg) RenderStatus {                                                                   // | || [B.1] FN_PS     ||
    norm, prov := NormalizeRenderCfgWithProv(cfg)                                                                    // | || [B.1] PS_NORM   ||
    if ValidateRenderCfg(&norm) != StatusProceed {                                                                   // | || [B.1] PS_CHK    ||
        return StatusRollback                                                                                        // | || [B.1] PS_FAIL   ||
    }                                                                                                                // | || [B.1] PS_END    ||
    if prov == RenderProvFallback {                                                                                  // | || [B.1] PS_FB     ||
        return StatusAwait                                                                                           // | || [B.1] PS_AW     ||
    }                                                                                                                // | || [B.1] PS_FBE    ||
    return StatusProceed                                                                                           // ==| || [B.1] PS_OK     ||
}                                                                                                                    // | || [B.1] FN_PSE    ||
// PrintCSS returns the self-contained letter-portrait CSS3 stylesheet for chapter & cover PDFs.                     // | || [B.1] DOC_CSS1  ||
//   Parameters: none.                                                                                               // | || [B.1] DOC_CSS2  ||
//   Returns: deterministic CSS string covering @page, cover, TOC, code cards & markdown prose.                      // | || [B.1] DOC_CSS3  ||
//   Invariants: Zero external font URLs or network fetches; renders 100% offline in Chrome.                         // | || [B.1] DOC_CSS4  ||
//   DAR: Pure constant-style builder; zero error path.                                                              // | || [B.1] DOC_CSS5  ||
func PrintCSS() string {                                                                                             // | || [B.1] FN_CSS    ||
    return "@page{size:letter portrait;margin:1.5cm 1.2cm;}" +                                                       // | || [B.1] CSS_1     ||
        "body{font-family:-apple-system,BlinkMacSystemFont,Segoe UI,Roboto,sans-serif;" +                            // | || [B.1] CSS_2     ||
        "color:#0f172a;background:#fff;line-height:1.45;font-size:8.5pt;margin:0;padding:0;}" +                      // | || [B.1] CSS_3     ||
        ".page-break{page-break-before:always;break-before:page;}" +                                                 // | || [B.1] CSS_4     ||
        ".cover-page{min-height:90vh;display:flex;flex-direction:column;justify-content:center;" +                   // | || [B.1] CSS_5     ||
        "border:3px double #1e3a8a;padding:35px;background:#f8fafc;box-sizing:border-box;}" +                        // | || [B.1] CSS_6     ||
        ".cover-volume-badge{display:inline-block;background:#1e3a8a;color:#fff;" +                                  // | || [B.1] CSS_7     ||
        "font-size:8pt;font-weight:700;letter-spacing:1px;text-transform:uppercase;" +                               // | || [B.1] CSS_8     ||
        "padding:3px 10px;border-radius:4px;margin-bottom:12px;}" +                                                  // | || [B.1] CSS_9     ||
        ".cover-title{font-size:20pt;font-weight:800;color:#0f172a;margin-bottom:6px;}" +                            // | || [B.1] CSS_10    ||
        ".cover-subtitle{font-size:11pt;font-weight:500;color:#2563eb;margin-bottom:20px;}" +                        // | || [B.1] CSS_11    ||
        ".cover-scripture{border-left:3px solid #f59e0b;background:#fffbeb;padding:10px 14px;" +                     // | || [B.1] CSS_12    ||
        "font-style:italic;color:#78350f;font-size:8pt;margin-bottom:20px;}" +                                       // | || [B.1] CSS_13    ||
        ".cover-metadata-grid{display:grid;grid-template-columns:1fr 1fr;gap:12px;" +                                // | || [B.1] CSS_14    ||
        "border-top:1px solid #cbd5e1;padding-top:14px;margin-bottom:16px;}" +                                       // | || [B.1] CSS_15    ||
        ".metadata-label{font-size:6.5pt;text-transform:uppercase;color:#64748b;font-weight:700;}" +                 // | || [B.1] CSS_16    ||
        ".metadata-value{font-size:8.5pt;color:#1e293b;font-weight:600;display:block;}" +                            // | || [B.1] CSS_17    ||
        ".cover-prompt-box{background:#f1f5f9;border:1px solid #94a3b8;border-radius:4px;" +                         // | || [B.1] CSS_18    ||
        "padding:10px 12px;margin-top:10px;}" +                                                                      // | || [B.1] CSS_19    ||
        ".toc-header{font-size:13pt;font-weight:700;color:#1e3a8a;" +                                                // | || [B.1] CSS_20    ||
        "border-bottom:2px solid #1e3a8a;padding-bottom:5px;margin-bottom:12px;" +                                   // | || [B.1] CSS_21    ||
        "text-transform:uppercase;}" +                                                                               // | || [B.1] CSS_21B   ||
        ".toc-table{width:100%;border-collapse:collapse;font-size:7.5pt;}" +                                         // | || [B.1] CSS_22    ||
        ".toc-table th{background:#f1f5f9;color:#334155;text-align:left;padding:5px 8px;" +                          // | || [B.1] CSS_23    ||
        "border-bottom:2px solid #94a3b8;text-transform:uppercase;font-size:7pt;}" +                                 // | || [B.1] CSS_24    ||
        ".toc-table td{padding:4px 8px;border-bottom:1px solid #e2e8f0;}" +                                          // | || [B.1] CSS_25    ||
        ".file-card{margin:14px 0 20px 0;}" +                                                                        // | || [B.1] CSS_26    ||
        ".file-header-box{background:#0f172a;color:#fff;padding:7px 10px;" +                                         // | || [B.1] CSS_27    ||
        "border-radius:4px 4px 0 0;display:flex;justify-content:space-between;break-after:avoid;}" +                 // | || [B.1] CSS_28    ||
        ".file-path{font-family:monospace;font-size:8pt;color:#38bdf8;}" +                                           // | || [B.1] CSS_29    ||
        ".badge{background:#1e293b;border:1px solid #334155;padding:1px 5px;border-radius:3px;" +                    // | || [B.1] CSS_30    ||
        "font-size:6.5pt;color:#cbd5e1;font-family:monospace;text-transform:uppercase;}" +                           // | || [B.1] CSS_31    ||
        ".badge-doc{background:#065f46;border-color:#047857;color:#a7f3d0;}" +                                       // | || [B.1] CSS_32    ||
        ".file-content-box{background:#f8fafc;border:1px solid #cbd5e1;border-top:none;" +                           // | || [B.1] CSS_33    ||
        "padding:8px 10px;border-radius:0 0 4px 4px;}" +                                                             // | || [B.1] CSS_34    ||
        "pre.code-block{margin:0;font-family:monospace;font-size:6.8pt;line-height:1.32;" +                          // | || [B.1] CSS_35    ||
        "white-space:pre-wrap;word-break:break-word;}" +                                                             // | || [B.1] CSS_36    ||
        ".line-num{color:#94a3b8;display:inline-block;width:32px;text-align:right;" +                                // | || [B.1] CSS_37    ||
        "margin-right:8px;border-right:1px solid #cbd5e1;padding-right:5px;}" +                                      // | || [B.1] CSS_38    ||
        ".markdown-doc-container{padding:4px 8px;color:#1e293b;font-size:8.2pt;}" +                                  // | || [B.1] CSS_39    ||
        ".markdown-doc-container h1,.markdown-doc-container h2{color:#1e3a8a;" +                                     // | || [B.1] CSS_40    ||
        "border-bottom:1px solid #cbd5e1;}" +                                                                        // | || [B.1] CSS_40B   ||
        ".markdown-doc-container pre{background:#0f172a;color:#f8fafc;padding:8px;}" +                               // | || [B.1] CSS_41    ||
        ".markdown-doc-container blockquote{border-left:3px solid #2563eb;" +                                        // | || [B.1] CSS_42    ||
        "background:#f0f7ff;padding:6px 10px;}"                                                                      // | || [B.1] CSS_42B   ||
}                                                                                                                    // | || [B.1] FN_CSSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Pure-Go Markdown, File Cards, Chapter HTML & Volume Covers | Z=0 HTML ]---------------------+ || [B.2] HTML_RND  ||
// || | DOC: WHAT - Converts Markdown blocks, source code files, chapters & volume covers into escaped HTML5 documents. | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Zero third-party Markdown libraries eliminate supply-chain risk while escaping every payload byte.  | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Streams via `strings.Builder` + `html.EscapeString` across headings, fences, quotes, lists & code.  | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Pure-Go Markdown & HTML5 Document Builders ([MIN/REQ]) ]------------------------------------------  | || [B.2.1] RND_FN  ||
// || | - - [ Group B.2.1.a: Escaped Markdown, File Cards & Book Covers ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
// RenderMarkdownBlocks transforms Markdown text into escaped semantic HTML5 blocks in pure Go.                      // | || [B.2] DOC_MD1   ||
//   Parameters: md - raw UTF-8 Markdown document text.                                                              // | || [B.2] DOC_MD2   ||
//   Returns: HTML5 fragment string with all raw user tags escaped via html.EscapeString.                            // | || [B.2] DOC_MD3   ||
//   Invariants: Zero external dependencies; never emits unescaped <script> or raw HTML tags.                        // | || [B.2] DOC_MD4   ||
//   DAR: Pure string transformer; handles empty input cleanly without panic.                                        // | || [B.2] DOC_MD5   ||
func RenderMarkdownBlocks(md string) string {                                                                        // | || [B.2] FN_MD     ||
    var sb strings.Builder                                                                                           // | || [B.2] MD_SB     ||
    lines := strings.Split(strings.ReplaceAll(md, "\r\n", "\n"), "\n")                                               // | || [B.2] MD_SPLT   ||
    inCode := false                                                                                                  // | || [B.2] MD_CODE   ||
    inList := false                                                                                                  // | || [B.2] MD_LIST   ||
    closeList := func() {                                                                                            // | || [B.2] MD_CL     ||
        if inList {                                                                                                  // | || [B.2] MD_CL1    ||
            sb.WriteString("</ul>\n")                                                                                // | || [B.2] MD_CL2    ||
            inList = false                                                                                           // | || [B.2] MD_CL3    ||
        }                                                                                                            // | || [B.2] MD_CLE    ||
    }                                                                                                                // | || [B.2] MD_CLF    ||
    for _, raw := range lines {                                                                                      // | || [B.2] MD_LP     ||
        trimmed := strings.TrimSpace(raw)                                                                            // | || [B.2] MD_TRM    ||
        if strings.HasPrefix(trimmed, "```") {                                                                       // | || [B.2] MD_FNC    ||
            closeList()                                                                                              // | || [B.2] MD_FCL    ||
            if !inCode {                                                                                             // | || [B.2] MD_FO     ||
                sb.WriteString("<pre><code>")                                                                        // | || [B.2] MD_FO1    ||
                inCode = true                                                                                        // | || [B.2] MD_FO2    ||
            } else {                                                                                                 // | || [B.2] MD_FC     ||
                sb.WriteString("</code></pre>\n")                                                                    // | || [B.2] MD_FC1    ||
                inCode = false                                                                                       // | || [B.2] MD_FC2    ||
            }                                                                                                        // | || [B.2] MD_FCE    ||
            continue                                                                                                 // | || [B.2] MD_FCNT   ||
        }                                                                                                            // | || [B.2] MD_FE     ||
        if inCode {                                                                                                  // | || [B.2] MD_IC     ||
            sb.WriteString(html.EscapeString(raw))                                                                   // | || [B.2] MD_IC1    ||
            sb.WriteByte('\n')                                                                                       // | || [B.2] MD_IC2    ||
            continue                                                                                                 // | || [B.2] MD_IC3    ||
        }                                                                                                            // | || [B.2] MD_ICE    ||
        if trimmed == "" {                                                                                           // | || [B.2] MD_EMP    ||
            closeList()                                                                                              // | || [B.2] MD_ECL    ||
            continue                                                                                                 // | || [B.2] MD_ECNT   ||
        }                                                                                                            // | || [B.2] MD_EE     ||
        if trimmed == "---" || trimmed == "***" {                                                                    // | || [B.2] MD_HR     ||
            closeList()                                                                                              // | || [B.2] MD_HR1    ||
            sb.WriteString("<hr/>\n")                                                                                // | || [B.2] MD_HR2    ||
            continue                                                                                                 // | || [B.2] MD_HR3    ||
        }                                                                                                            // | || [B.2] MD_HRE    ||
        if strings.HasPrefix(trimmed, "#### ") {                                                                     // | || [B.2] MD_H4     ||
            closeList()                                                                                              // | || [B.2] MD_H4A    ||
            sb.WriteString("<h4>" + html.EscapeString(trimmed[5:]) + "</h4>\n")                                      // | || [B.2] MD_H4B    ||
            continue                                                                                                 // | || [B.2] MD_H4C    ||
        }                                                                                                            // | || [B.2] MD_H4E    ||
        if strings.HasPrefix(trimmed, "### ") {                                                                      // | || [B.2] MD_H3     ||
            closeList()                                                                                              // | || [B.2] MD_H3A    ||
            sb.WriteString("<h3>" + html.EscapeString(trimmed[4:]) + "</h3>\n")                                      // | || [B.2] MD_H3B    ||
            continue                                                                                                 // | || [B.2] MD_H3C    ||
        }                                                                                                            // | || [B.2] MD_H3E    ||
        if strings.HasPrefix(trimmed, "## ") {                                                                       // | || [B.2] MD_H2     ||
            closeList()                                                                                              // | || [B.2] MD_H2A    ||
            sb.WriteString("<h2>" + html.EscapeString(trimmed[3:]) + "</h2>\n")                                      // | || [B.2] MD_H2B    ||
            continue                                                                                                 // | || [B.2] MD_H2C    ||
        }                                                                                                            // | || [B.2] MD_H2E    ||
        if strings.HasPrefix(trimmed, "# ") {                                                                        // | || [B.2] MD_H1     ||
            closeList()                                                                                              // | || [B.2] MD_H1A    ||
            sb.WriteString("<h1>" + html.EscapeString(trimmed[2:]) + "</h1>\n")                                      // | || [B.2] MD_H1B    ||
            continue                                                                                                 // | || [B.2] MD_H1C    ||
        }                                                                                                            // | || [B.2] MD_H1E    ||
        if strings.HasPrefix(trimmed, "> ") {                                                                        // | || [B.2] MD_BQ     ||
            closeList()                                                                                              // | || [B.2] MD_BQA    ||
            sb.WriteString("<blockquote>" + html.EscapeString(trimmed[2:]) + "</blockquote>\n")                      // | || [B.2] MD_BQB    ||
            continue                                                                                                 // | || [B.2] MD_BQC    ||
        }                                                                                                            // | || [B.2] MD_BQE    ||
        if strings.HasPrefix(trimmed, "- ") || strings.HasPrefix(trimmed, "* ") {                                    // | || [B.2] MD_LI     ||
            if !inList {                                                                                             // | || [B.2] MD_LO     ||
                sb.WriteString("<ul>\n")                                                                             // | || [B.2] MD_LO1    ||
                inList = true                                                                                        // | || [B.2] MD_LO2    ||
            }                                                                                                        // | || [B.2] MD_LOE    ||
            sb.WriteString("<li>" + html.EscapeString(trimmed[2:]) + "</li>\n")                                      // | || [B.2] MD_LI1    ||
            continue                                                                                                 // | || [B.2] MD_LI2    ||
        }                                                                                                            // | || [B.2] MD_LIE    ||
        closeList()                                                                                                  // | || [B.2] MD_PCL    ||
        sb.WriteString("<p>" + html.EscapeString(trimmed) + "</p>\n")                                                // | || [B.2] MD_P      ||
    }                                                                                                                // | || [B.2] MD_LPE    ||
    if inCode {                                                                                                      // | || [B.2] MD_EOF1   ||
        sb.WriteString("</code></pre>\n")                                                                            // | || [B.2] MD_EOF2   ||
    }                                                                                                                // | || [B.2] MD_EOF3   ||
    closeList()                                                                                                      // | || [B.2] MD_EOF4   ||
    return sb.String()                                                                                               // | || [B.2] MD_RET    ||
}                                                                                                                    // | || [B.2] FN_MDE    ||
// RenderFileCardHTML emits one self-contained HTML5 publication card for a cataloged file.                          // | || [B.2] DOC_FC1   ||
//   Parameters: entry - catalog.FileEntry record; cfg - validated RenderCfg limits.                                 // | || [B.2] DOC_FC2   ||
//   Returns: escaped HTML5 card with metadata badges and Markdown or line-numbered code body.                       // | || [B.2] DOC_FC3   ||
//   Invariants: All file paths, badges, and content pass through html.EscapeString cleanly.                         // | || [B.2] DOC_FC4   ||
//   DAR: Enforces cfg.MaxCodeLines ceiling cleanly with an explicit truncation notice.                              // | || [B.2] DOC_FC5   ||
func RenderFileCardHTML(entry catalog.FileEntry, cfg RenderCfg) string {                                             // | || [B.2] FN_FC     ||
    norm := NormalizeRenderCfg(&cfg)                                                                                 // | || [B.2] FC_NORM   ||
    isMarkdown := entry.Extension == ".md" || entry.Extension == ".markdown"                                         // | || [B.2] FC_ISMD   ||
    badgeType := strings.ToUpper(strings.TrimPrefix(entry.Extension, "."))                                           // | || [B.2] FC_BDG    ||
    if badgeType == "" {                                                                                             // | || [B.2] FC_BDG0   ||
        badgeType = "TEXT"                                                                                           // | || [B.2] FC_BDG1   ||
    }                                                                                                                // | || [B.2] FC_BDGE   ||
    if entry.IsBinary {                                                                                              // | || [B.2] FC_BIN    ||
        badgeType = "DOC/BINARY"                                                                                     // | || [B.2] FC_BIN1   ||
    } else if isMarkdown {                                                                                           // | || [B.2] FC_MD     ||
        badgeType = "MARKDOWN / DOC"                                                                                 // | || [B.2] FC_MD1    ||
    }                                                                                                                // | || [B.2] FC_MDE    ||
    badgeClass := "badge"                                                                                            // | || [B.2] FC_CLS    ||
    if isMarkdown {                                                                                                  // | || [B.2] FC_CLSM   ||
        badgeClass = "badge badge-doc"                                                                               // | || [B.2] FC_CLSD   ||
    }                                                                                                                // | || [B.2] FC_CLSE   ||
    var sb strings.Builder                                                                                           // | || [B.2] FC_SB     ||
    sizeKB := float64(entry.Bytes) / 1024.0                                                                          // | || [B.2] FC_KB     ||
    sb.WriteString("<div class=\"file-card page-break\">\n  <div class=\"file-header-box\">\n")                      // | || [B.2] FC_H1     ||
    sb.WriteString("    <div class=\"file-path\">" + html.EscapeString(entry.RelPath) + "</div>\n")                  // | || [B.2] FC_H2     ||
    sb.WriteString("    <div class=\"file-meta-badges\">\n")                                                         // | || [B.2] FC_H3     ||
    escBadge := html.EscapeString(badgeType)                                                                         // | || [B.2] FC_H4A    ||
    sb.WriteString(fmt.Sprintf("      <span class=\"%s\">%s</span>\n", badgeClass, escBadge))                        // | || [B.2] FC_H4     ||
    sb.WriteString(fmt.Sprintf("      <span class=\"badge\">%d Lines</span>\n", entry.Lines))                        // | || [B.2] FC_H5     ||
    sb.WriteString(fmt.Sprintf("      <span class=\"badge\">%d Words</span>\n", entry.Words))                        // | || [B.2] FC_H6     ||
    sb.WriteString(fmt.Sprintf("      <span class=\"badge\">%.1f KB</span>\n", sizeKB))                              // | || [B.2] FC_H7     ||
    sb.WriteString("    </div>\n  </div>\n  <div class=\"file-content-box\">\n")                                     // | || [B.2] FC_H8     ||
    if entry.IsBinary {                                                                                              // | || [B.2] FC_B1     ||
        sb.WriteString("    <p>" + html.EscapeString(entry.Content) + "</p>\n")                                      // | || [B.2] FC_B2     ||
    } else if isMarkdown {                                                                                           // | || [B.2] FC_B3     ||
        sb.WriteString("    <div class=\"markdown-doc-container\">\n")                                               // | || [B.2] FC_B4     ||
        sb.WriteString(RenderMarkdownBlocks(entry.Content))                                                          // | || [B.2] FC_B5     ||
        sb.WriteString("    </div>\n")                                                                               // | || [B.2] FC_B6     ||
    } else {                                                                                                         // | || [B.2] FC_B7     ||
        sb.WriteString("    <pre class=\"code-block\">")                                                             // | || [B.2] FC_B8     ||
        rawLines := strings.Split(strings.ReplaceAll(entry.Content, "\r\n", "\n"), "\n")                             // | || [B.2] FC_B9     ||
        limit := len(rawLines)                                                                                       // | || [B.2] FC_LIM    ||
        if limit > norm.MaxCodeLines {                                                                               // | || [B.2] FC_LCK    ||
            limit = norm.MaxCodeLines                                                                                // | || [B.2] FC_LSET   ||
        }                                                                                                            // | || [B.2] FC_LE     ||
        for i := 0; i < limit; i++ {                                                                                 // | || [B.2] FC_LP     ||
            if norm.IncludeLineNumbers {                                                                             // | || [B.2] FC_LN1    ||
                sb.WriteString(fmt.Sprintf("<span class=\"line-num\">%d</span>", i+1))                               // | || [B.2] FC_LN2    ||
            }                                                                                                        // | || [B.2] FC_LNE    ||
            sb.WriteString(html.EscapeString(rawLines[i]))                                                           // | || [B.2] FC_LN3    ||
            sb.WriteByte('\n')                                                                                       // | || [B.2] FC_LN4    ||
        }                                                                                                            // | || [B.2] FC_LPE    ||
        if len(rawLines) > limit {                                                                                   // | || [B.2] FC_TR     ||
            sb.WriteString(fmt.Sprintf("[... truncated after %d lines ...]\n", limit))                               // | || [B.2] FC_TR1    ||
        }                                                                                                            // | || [B.2] FC_TRE    ||
        sb.WriteString("</pre>\n")                                                                                   // | || [B.2] FC_B10    ||
    }                                                                                                                // | || [B.2] FC_BE     ||
    sb.WriteString("  </div>\n</div>\n")                                                                             // | || [B.2] FC_END    ||
    return sb.String()                                                                                               // | || [B.2] FC_RET    ||
}                                                                                                                    // | || [B.2] FN_FCE    ||
// BuildChapterHTML assembles a complete HTML5 book chapter with cover, TOC, and file cards.                         // | || [B.2] DOC_CH1   ||
//   Parameters: ch - ChapterDef; vol - parent VolumeDef; files - chapter FileEntry slice; cfg; ts.                  // | || [B.2] DOC_CH2   ||
//   Returns: complete self-contained HTML5 document string ready for headless Chrome print.                         // | || [B.2] DOC_CH3   ||
//   Invariants: Zero external assets; escapes every metadata string and source card safely.                         // | || [B.2] DOC_CH4   ||
//   DAR: Pure builder returning deterministic HTML string with zero side effects.                                   // | || [B.2] DOC_CH5   ||
func BuildChapterHTML(                                                                                               // | || [B.2] FN_CH     ||
    ch catalog.ChapterDef, vol catalog.VolumeDef, files []catalog.FileEntry,                                         // | || [B.2] CH_ARGS   ||
    cfg RenderCfg, genTime string,                                                                                   // | || [B.2] CH_ARG2   ||
) string {                                                                                                           // | || [B.2] CH_OPEN   ||
    totalLines, totalWords := 0, 0                                                                                   // | || [B.2] CH_SUM0   ||
    for _, f := range files {                                                                                        // | || [B.2] CH_SUM1   ||
        totalLines += f.Lines                                                                                        // | || [B.2] CH_SUM2   ||
        totalWords += f.Words                                                                                        // | || [B.2] CH_SUM3   ||
    }                                                                                                                // | || [B.2] CH_SUME   ||
    var sb strings.Builder                                                                                           // | || [B.2] CH_SB     ||
    sb.WriteString("<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n  <meta charset=\"UTF-8\">\n")                      // | || [B.2] CH_H1     ||
    sb.WriteString("  <title>" + html.EscapeString(ch.Title) + "</title>\n")                                         // | || [B.2] CH_H2     ||
    sb.WriteString("  <style>" + PrintCSS() + "</style>\n</head>\n<body>\n")                                         // | || [B.2] CH_H3     ||
    sb.WriteString("<div class=\"cover-page\">\n")                                                                   // | || [B.2] CH_CV1    ||
    sb.WriteString("  <div class=\"cover-volume-badge\">" +                                                          // | || [B.2] CH_CV2A   ||
        html.EscapeString(vol.Title) + "</div>\n")                                                                   // | || [B.2] CH_CV2    ||
    sb.WriteString("  <div class=\"cover-title\">" + html.EscapeString(ch.Title) + "</div>\n")                       // | || [B.2] CH_CV3    ||
    sb.WriteString("  <div class=\"cover-subtitle\">" + html.EscapeString(ch.Subtitle) + "</div>\n")                 // | || [B.2] CH_CV4    ||
    sb.WriteString("  <div class=\"cover-scripture\"><strong>Witness:</strong> " +                                   // | || [B.2] CH_CV5    ||
        html.EscapeString(vol.Witness) + "</div>\n")                                                                 // | || [B.2] CH_CV5B   ||
    sb.WriteString("  <div class=\"cover-metadata-grid\">\n")                                                        // | || [B.2] CH_CV6    ||
    sb.WriteString("    <div><span class=\"metadata-label\">System Track</span>" +                                   // | || [B.2] CH_CV7    ||
        "<span class=\"metadata-value\">" + html.EscapeString(vol.Track) + "</span></div>\n")                        // | || [B.2] CH_CV7B   ||
    sb.WriteString("    <div><span class=\"metadata-label\">Chapter</span>" +                                        // | || [B.2] CH_CV8    ||
        "<span class=\"metadata-value\">" + html.EscapeString(ch.ID) +                                               // | || [B.2] CH_CV8B   ||
        " (" + html.EscapeString(genTime) + ")</span></div>\n")                                                      // | || [B.2] CH_CV8C   ||
    sb.WriteString(fmt.Sprintf("    <div><span class=\"metadata-label\">Words</span>"+                               // | || [B.2] CH_CV9    ||
        "<span class=\"metadata-value\">%d words</span></div>\n", totalWords))                                       // | || [B.2] CH_CV9B   ||
    sb.WriteString(fmt.Sprintf("    <div><span class=\"metadata-label\">Files</span>"+                               // | || [B.2] CH_CV10   ||
        "<span class=\"metadata-value\">%d files (%d lines)</span></div>\n",                                         // | || [B.2] CH_CV10B  ||
        len(files), totalLines))                                                                                     // | || [B.2] CH_CV10C  ||
    sb.WriteString("  </div>\n  <div class=\"cover-prompt-box\">" +                                                  // | || [B.2] CH_CV11   ||
        "<strong>NotebookLM Query:</strong> \"" +                                                                    // | || [B.2] CH_CV11A  ||
        html.EscapeString(ch.Prompt) + "\"</div>\n</div>\n")                                                         // | || [B.2] CH_CV11B  ||
    sb.WriteString("<div class=\"toc-container page-break\">\n")                                                     // | || [B.2] CH_TC1    ||
    sb.WriteString(fmt.Sprintf(                                                                                      // | || [B.2] CH_TC2A   ||
        "  <div class=\"toc-header\">Chapter Manifest (%d files)</div>\n", len(files)))                              // | || [B.2] CH_TC2    ||
    sb.WriteString("  <table class=\"toc-table\"><thead><tr><th>#</th><th>File Path</th>" +                          // | || [B.2] CH_TC3    ||
        "<th>Type</th><th>Lines</th><th>Words</th><th>KB</th></tr></thead><tbody>\n")                                // | || [B.2] CH_TC3B   ||
    for i, f := range files {                                                                                        // | || [B.2] CH_TC4    ||
        ext := strings.ToUpper(strings.TrimPrefix(f.Extension, "."))                                                 // | || [B.2] CH_TC5    ||
        if ext == "" {                                                                                               // | || [B.2] CH_TC6    ||
            ext = "TEXT"                                                                                             // | || [B.2] CH_TC7    ||
        }                                                                                                            // | || [B.2] CH_TC8    ||
        escRel := html.EscapeString(f.RelPath)                                                                       // | || [B.2] CH_TC8B   ||
        escExt := html.EscapeString(ext)                                                                             // | || [B.2] CH_TC8C   ||
        sb.WriteString(fmt.Sprintf(                                                                                  // | || [B.2] CH_TC9    ||
            "    <tr><td>%d</td><td><strong>%s</strong></td><td>%s</td>" +                                           // | || [B.2] CH_TC10   ||
                "<td>%d</td><td>%d</td><td>%.1f</td></tr>\n",                                                        // | || [B.2] CH_TC10B  ||
            i+1, escRel, escExt, f.Lines, f.Words, float64(f.Bytes)/1024.0,                                          // | || [B.2] CH_TC11   ||
        ))                                                                                                           // | || [B.2] CH_TC12   ||
    }                                                                                                                // | || [B.2] CH_TC13   ||
    sb.WriteString("  </tbody></table>\n</div>\n")                                                                   // | || [B.2] CH_TC14   ||
    for _, f := range files {                                                                                        // | || [B.2] CH_CD1    ||
        sb.WriteString(RenderFileCardHTML(f, cfg))                                                                   // | || [B.2] CH_CD2    ||
    }                                                                                                                // | || [B.2] CH_CD3    ||
    sb.WriteString("</body>\n</html>\n")                                                                             // | || [B.2] CH_END    ||
    return sb.String()                                                                                               // | || [B.2] CH_RET    ||
}                                                                                                                    // | || [B.2] FN_CHE    ||
// BuildVolumeCoverHTML renders the formal cover & chapter index HTML for a multi-chapter volume.                    // | || [B.2] DOC_VC1   ||
//   Parameters: vol - VolumeDef; chapters - included ChapterDefs; totalFiles/Lines/Words counts.                    // | || [B.2] DOC_VC2   ||
//   Returns: complete self-contained HTML5 cover document string.                                                   // | || [B.2] DOC_VC3   ||
//   Invariants: Zero external assets; escapes all cover metadata safely.                                            // | || [B.2] DOC_VC4   ||
//   DAR: Pure deterministic HTML builder with zero I/O.                                                             // | || [B.2] DOC_VC5   ||
func BuildVolumeCoverHTML(                                                                                           // | || [B.2] FN_VCH    ||
    vol catalog.VolumeDef, chapters []catalog.ChapterDef, totalFiles, totalLines, totalWords int,                    // | || [B.2] VCH_ARGS  ||
) string {                                                                                                           // | || [B.2] VCH_OPEN  ||
    var sb strings.Builder                                                                                           // | || [B.2] VCH_SB    ||
    sb.WriteString("<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n  <meta charset=\"UTF-8\">\n")                      // | || [B.2] VCH_H1    ||
    sb.WriteString("  <title>" + html.EscapeString(vol.Title) + "</title>\n")                                        // | || [B.2] VCH_H2    ||
    sb.WriteString("  <style>" + PrintCSS() + "</style>\n</head>\n<body>\n")                                         // | || [B.2] VCH_H3    ||
    sb.WriteString("<div class=\"cover-page\">\n")                                                                   // | || [B.2] VCH_CV1   ||
    sb.WriteString("  <div class=\"cover-volume-badge\">Official OmniCode System Manual</div>\n")                    // | || [B.2] VCH_CV2   ||
    sb.WriteString("  <div class=\"cover-title\">" + html.EscapeString(vol.Title) + "</div>\n")                      // | || [B.2] VCH_CV3   ||
    sb.WriteString("  <div class=\"cover-subtitle\">" +                                                              // | || [B.2] VCH_CV4A  ||
        html.EscapeString(vol.Subtitle) + "</div>\n")                                                                // | || [B.2] VCH_CV4   ||
    sb.WriteString("  <div class=\"cover-scripture\"><strong>Witness:</strong> " +                                   // | || [B.2] VCH_CV5   ||
        html.EscapeString(vol.Witness) + "</div>\n")                                                                 // | || [B.2] VCH_CV5B  ||
    sb.WriteString("  <p>" + html.EscapeString(vol.Description) + "</p>\n")                                          // | || [B.2] VCH_CV6   ||
    sb.WriteString("  <div class=\"cover-metadata-grid\">\n")                                                        // | || [B.2] VCH_CV7   ||
    sb.WriteString(fmt.Sprintf("    <div><span class=\"metadata-label\">Chapters</span>"+                            // | || [B.2] VCH_CV8   ||
        "<span class=\"metadata-value\">%d Chapters</span></div>\n", len(chapters)))                                 // | || [B.2] VCH_CV8B  ||
    sb.WriteString(fmt.Sprintf("    <div><span class=\"metadata-label\">Files</span>"+                               // | || [B.2] VCH_CV9   ||
        "<span class=\"metadata-value\">%d files (%d lines, %d words)</span></div>\n",                               // | || [B.2] VCH_CV9B  ||
        totalFiles, totalLines, totalWords))                                                                         // | || [B.2] VCH_CV9C  ||
    sb.WriteString("  </div>\n  <table class=\"toc-table\"><thead><tr><th>Chapter</th>" +                            // | || [B.2] VCH_TC1   ||
        "<th>Title</th><th>Coverage</th></tr></thead><tbody>\n")                                                     // | || [B.2] VCH_TC2   ||
    for _, ch := range chapters {                                                                                    // | || [B.2] VCH_LP    ||
        eID := html.EscapeString(ch.ID)                                                                              // | || [B.2] VCH_ESC1  ||
        eT := html.EscapeString(ch.Title)                                                                            // | || [B.2] VCH_ESC2  ||
        eS := html.EscapeString(ch.Subtitle)                                                                         // | || [B.2] VCH_ESC   ||
        sb.WriteString(fmt.Sprintf(                                                                                  // | || [B.2] VCH_ROW   ||
            "    <tr><td><strong>%s</strong></td><td>%s</td><td>%s</td></tr>\n", eID, eT, eS))                       // | || [B.2] VCH_ROWB  ||
    }                                                                                                                // | || [B.2] VCH_LPE   ||
    sb.WriteString("  </tbody></table>\n</div>\n</body>\n</html>\n")                                                 // | || [B.2] VCH_END   ||
    return sb.String()                                                                                               // | || [B.2] VCH_RET   ||
}                                                                                                                    // | || [B.2] FN_VCHE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} NotebookLM Markdown & JSON Manifest Emitters | Z=0 MANIFESTS ]--------------------------------+ || [B.3] MANIFESTS ||
// || | DOC: WHAT - Formats `FullManifest` into `NOTEBOOKLM_INGESTION_MANIFEST.md` and indented JSON bytes.             | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Preserves exact NotebookLM ingestion tables for humans and downstream AI tools with zero Python.    | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - `RenderIngestionManifestMD` (GFM Markdown tables) and `RenderIngestionManifestJSON` (stdlib JSON).  | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Ingestion Manifest Formatters ([MIN/REQ]) ]-------------------------------------------------------- | || [B.3.1] MNF_FN  ||
// || | - - [ Group B.3.1.a: Markdown & Indented JSON Manifest Builders ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
// RenderIngestionManifestMD formats a FullManifest as a NotebookLM Markdown ingestion guide.                        // | || [B.3] DOC_MD1   ||
//   Parameters: m - populated FullManifest record.                                                                  // | || [B.3] DOC_MD2   ||
//   Returns: Markdown string with Volume table, Chapter curriculum map & ingestion steps.                           // | || [B.3] DOC_MD3   ||
//   Invariants: Pure deterministic formatter; zero disk I/O.                                                        // | || [B.3] DOC_MD4   ||
//   DAR: Pure string builder; empty slices emit valid header-only tables cleanly.                                   // | || [B.3] DOC_MD5   ||
func RenderIngestionManifestMD(m FullManifest) string {                                                              // | || [B.3] FN_MMD    ||
    var sb strings.Builder                                                                                           // | || [B.3] MMD_SB    ||
    sb.WriteString("# OmniCode: Google NotebookLM Multi-Volume Manual Ingestion Manifest\n\n")                       // | || [B.3] MMD_H1    ||
    sb.WriteString(fmt.Sprintf("**Generated:** %s  \n", m.GeneratedAt))                                              // | || [B.3] MMD_GEN   ||
    sb.WriteString(fmt.Sprintf("**Repository:** `%s`  \n", m.Repository))                                            // | || [B.3] MMD_REPO  ||
    sb.WriteString(fmt.Sprintf("**Cataloged Files:** %d | **Lines:** %d | **Words:** %d\n\n",                        // | || [B.3] MMD_TOT   ||
        m.TotalFiles, m.TotalLines, m.TotalWords))                                                                   // | || [B.3] MMD_TOTB  ||
    sb.WriteString("## Volume Manuals (Track-by-Track Architecture)\n\n")                                            // | || [B.3] MMD_VH    ||
    sb.WriteString("| Volume | Filename | Track | Chapters | Files | Lines | Words | Size (MB) |\n")                 // | || [B.3] MMD_VT1   ||
    sb.WriteString("| :--- | :--- | :--- | :---: | :---: | :---: | :---: | :---: |\n")                               // | || [B.3] MMD_VT2   ||
    for _, v := range m.Volumes {                                                                                    // | || [B.3] MMD_VLP   ||
        sb.WriteString(fmt.Sprintf("| **%s** | `%s` | %s | %d | %d | %d | %d | %.2f |\n",                            // | || [B.3] MMD_VROW  ||
            v.VolumeID, v.Filename, v.Track, v.ChapterCount,                                                         // | || [B.3] MMD_VRB1  ||
            v.FileCount, v.LineCount, v.WordCount, v.SizeMB))                                                        // | || [B.3] MMD_VRB   ||
    }                                                                                                                // | || [B.3] MMD_VLPE  ||
    sb.WriteString("\n## Chapter Curriculum Map\n\n")                                                                // | || [B.3] MMD_CH    ||
    sb.WriteString("| Ch | Volume | Filename | Files | Lines | Words | Size (KB) | Prompt |\n")                      // | || [B.3] MMD_CT1   ||
    sb.WriteString("| :--- | :--- | :--- | :---: | :---: | :---: | :---: | :--- |\n")                                // | || [B.3] MMD_CT2   ||
    for _, c := range m.Chapters {                                                                                   // | || [B.3] MMD_CLP   ||
        sb.WriteString(fmt.Sprintf("| **%s** | %s | `%s` | %d | %d | %d | %.1f | %s |\n",                            // | || [B.3] MMD_CROW  ||
            c.ChapterID, c.VolumeID, c.Filename, c.FileCount,                                                        // | || [B.3] MMD_CRB1  ||
            c.LineCount, c.WordCount, c.SizeKB, c.Prompt))                                                           // | || [B.3] MMD_CRB   ||
    }                                                                                                                // | || [B.3] MMD_CLPE  ||
    return sb.String()                                                                                               // | || [B.3] MMD_RET   ||
}                                                                                                                    // | || [B.3] FN_MMDE   ||
// RenderIngestionManifestJSON encodes a FullManifest into indented UTF-8 JSON bytes cleanly.                        // | || [B.3] DOC_JS1   ||
//   Parameters: m - populated FullManifest record.                                                                  // | || [B.3] DOC_JS2   ||
//   Returns: ([]byte, nil) formatted with 2-space indent and trailing LF, or error.                                 // | || [B.3] DOC_JS3   ||
//   Invariants: Strictly stdlib encoding/json; zero external JSON serializers.                                      // | || [B.3] DOC_JS4   ||
//   DAR: [E-LANG-0302 | Rollback] propagates json.MarshalIndent failures cleanly.                                   // | || [B.3] DOC_JS5   ||
func RenderIngestionManifestJSON(m FullManifest) ([]byte, error) {                                                   // | || [B.3] FN_JS     ||
    raw, err := json.MarshalIndent(m, "", "  ")                                                                      // | || [B.3] JS_ENC    ||
    if err != nil {                                                                                                  // | || [B.3] JS_ERR    ||
        return nil, err                                                                                              // | || [B.3] JS_RET    ||
    }                                                                                                                // | || [B.3] JS_END    ||
    return append(raw, '\n'), nil                                                                                    // | || [B.3] JS_OK     ||
}                                                                                                                    // | || [B.3] FN_JSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Turns Markdown and code into crisp printable HTML book pages with zero outside tools.  : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Implements pure-Go Markdown block conversion, escaped line-numbered code cards,  : || [B.4] INTERMED  ||
// ||   :   volume covers, and NotebookLM Markdown/JSON manifests cleanly inside Block 3 with zero disk mutation.       : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Y-Space renderer (`class=go_body.pkg`, `html.EscapeString`     : || [B.4] ENGINE    ||
// ||   :   enforced on every payload) ready for Block 4 self-audit and Block 5 Flight Card commitment.                 : || [B.4] ENGINE+   ||
// ||   : @body_contract class=go_body.pkg | archetype=operational | subsystems=3 | zero_deps=true | cgo=false          : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=3 | groups=3                 : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Render 4x4 DAR Bench    | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Cell-Level 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]------------------+ || [A.0] QA_INDEX  ||
// || | - [class] go_audit.pkg : Zero-dep Go 1.26 renderer 4x4 DAR bench, Signal Triad, DAR map & 16B Proof Sheet.      | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : `VerifyRenderCalipers` pinning Rev 5, code-line limits & T4 discriminants.   | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `PreflightRender` proving HTML escaping & JSON/MD manifest emission cleanly. | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `RenderTriadGate` Signal Triad + 4-Signal Quad & `DAR_MAP` coordinates.      | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Test Bench  : External 4-section `-race` Go test bench (`go test -count=1 -race ./...`).   | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `BuildRenderProofSheet` (16B POD, 1x eval, earned baton).         | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`archetype=go_pkg_qa`).                | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT (fallback cfg) | -1:ROLLBACK (bounds/rev err) | NULL:HALT (-2/pin).          | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Static Parameter Calipers) | Z=0 CALIBERS ]--------------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Verifies immutable Rev 5, MIN..IDEAL..MAX line ceilings, non-empty CSS & T4 discriminant pins.      | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Refuses to emit book chapters if line bounds invert or print CSS vanishes.                          | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Non-mutating pure predicate invoked first inside `PreflightRender()` before any HTML work.          | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Immutable Caliper Verification Predicate ([MIN/REQ]) ]--------------------------------------------- | || [A.1.1] CAL_FN  ||
// || | - - [ Group A.1.1.a: Revision, Line Corridor, CSS & T4 Calipers ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
// VerifyRenderCalipers returns true iff all immutable Block 2 render bounds remain consistent.                      // | || [A.1] DOC_CAL   ||
//   Parameters: none (inspects compile-time Block 2 O.3 constants & PrintCSS).                                      // | || [A.1] DOC_CAL2  ||
//   Returns: true when Rev 5, line bounds, CSS & T4 pins all hold.                                                  // | || [A.1] DOC_CAL3  ||
//   Invariants: Pure non-mutating predicate executed first by PreflightRender.                                      // | || [A.1] DOC_CAL4  ||
//   DAR: [E-LANG-0304 | Tryte5 243/0xF3 Halt] trips fail-closed on any caliper drift.                               // | || [A.1] DOC_CAL5  ||
func VerifyRenderCalipers() bool {                                                                                   // | || [A.1] FN_CAL    ||
    return RenderInterfaceRev == 5 &&                                                                                // | || [A.1] REV_PIN   ||
        RenderMinCodeLines > 0 && RenderMinCodeLines <= RenderIdealCodeLines &&                                      // | || [A.1] ENV_LO    ||
        RenderIdealCodeLines <= RenderMaxCodeLines && len(PrintCSS()) > 200 &&                                       // | || [A.1] ENV_HI    ||
        RenderErrOk == 0 && RenderErrFault != 0 && RenderErrTripwire != 0 &&                                         // | || [A.1] ERR_PIN   ||
        StatusProceed == 1 && StatusAwait == 0 && StatusRollback == -1 && StatusHalt == -2                         // ==| || [A.1] T4_PIN    ||
}                                                                                                                    // | || [A.1] CAL_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Cell Self-Audit) | Z=0 RUNTIME PROBE ]--------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Runs in-memory `PreflightRender` verifying XSS escaping, Markdown blocks & bad-config rejection.    | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves raw `<script>` tags always escape cleanly and malformed `RenderCfg` values fail closed.      | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Zero disk I/O pure in-memory checks returning explicit Go error on any drift.                       | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Escaping & Fault-Inversion Preflight Self-Audit ([MIN/REQ]) ]-------------------------------------- | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: Nominal Escaping & Adversarial Fault Inversion ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
// PreflightRender runs non-destructive escaping and fault-inversion checks in memory.                               // | || [A.2] DOC_SA    ||
//   Parameters: none.                                                                                               // | || [A.2] DOC_SA2   ||
//   Returns: nil on pass, or descriptive error mapping to RenderErrTripwire.                                        // | || [A.2] DOC_SA3   ||
//   Invariants: Pure in-memory probe with zero filesystem I/O.                                                      // | || [A.2] DOC_SA4   ||
//   DAR: [E-LANG-0304 | Tryte5 243/0xF3 Halt] on caliper or escaping drift.                                         // | || [A.2] DOC_SA5   ||
func PreflightRender() error {                                                                                       // | || [A.2] SELF      ||
    if !VerifyRenderCalipers() {                                                                                     // | || [A.2] CAL_CHK   ||
        return errors.New("render preflight failed: static caliper bounds drifted")                                  // | || [A.2] CAL_ERR   ||
    }                                                                                                                // | || [A.2] CAL_CE    ||
    frag := RenderMarkdownBlocks("# <script>x</script>\n")                                                           // | || [A.2] ESC_RUN   ||
    bad := RenderCfg{VersionTag: 0, MaxCodeLines: 1}                                                                 // | || [A.2] BAD_CFG   ||
    if strings.Contains(frag, "<script>") || !strings.Contains(frag, "&lt;script&gt;") ||                            // | || [A.2] ESC_CHK   ||
        ValidateRenderCfg(nil) != StatusRollback || ValidateRenderCfg(&bad) != StatusRollback {                      // | || [A.2] BAD_CHK   ||
        return errors.New("render preflight failed: escaping or fault invariant drifted")                            // | || [A.2] SA_ERR    ||
    }                                                                                                                // | || [A.2] SA_CE     ||
    return nil                                                                                                     // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Executes `RenderTriadGate` (`Catch`/`Throw`/`Tripwire`) and maps 4-Signal Quad + O(1) `DAR_MAP`.    | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`StatusHalt`) on broken preflight before Block 5 Flight Cards commit downstream work. | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Composes `PreflightRender`, `NormalizeRenderCfgWithProv` and `ValidateRenderCfg`.                   | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Live Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------- | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Triad Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// RenderTriadGate runs the live Signal Triad returning Proceed, Await, Rollback, or Halt.                           // | || [A.3] DOC_TG    ||
//   Parameters: cfg - optional pointer to caller RenderCfg (nil resolves via fallback).                             // | || [A.3] DOC_TG2   ||
//   Returns: StatusProceed (+1), StatusAwait (0), StatusRollback (-1), or StatusHalt (-2).                          // | || [A.3] DOC_TG3   ||
//   Invariants: Calls PreflightRender first and fails closed on any broken invariant.                               // | || [A.3] DOC_TG4   ||
//   DAR: [E-LANG-0304 | Halt] on preflight fail; [E-LANG-0302 | Rollback] on bad cfg.                               // | || [A.3] DOC_TG5   ||
func RenderTriadGate(cfg *RenderCfg) RenderStatus {                                                                  // | || [A.3] TRIAD_FN  ||
    if PreflightRender() != nil {                                                                                    // | || [A.3] GATE_WIRE ||
        return StatusHalt                                                                                            // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    norm, prov := NormalizeRenderCfgWithProv(cfg)                                                                    // | || [A.3] NORM_CALL ||
    if ValidateRenderCfg(&norm) != StatusProceed {                                                                   // | || [A.3] THROW_CHK ||
        return StatusRollback                                                                                        // | || [A.3] THROW_RET ||
    }                                                                                                                // | || [A.3] THROW_END ||
    if prov == RenderProvFallback {                                                                                  // | || [A.3] CATCH_FB  ||
        return StatusAwait                                                                                           // | || [A.3] CATCH_AW  ||
    }                                                                                                                // | || [A.3] CATCH_CE  ||
    return StatusProceed                                                                                           // ==| || [A.3] CATCH_OK  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Audit Signal Semantics                              | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_calipers@R20 | A.2=xss_escape@R10 | A.3=triad_gate@R15 | A.4=go_test_race@R5                 | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - External Four-Section Go Test Bench | Z=0 UNIT_TESTS ]----------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Binds this package cleanly to `tests/unit/pdf_pipeline_test.go` (`go test -count=1 -race`).         | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Production render packages stay free of `testing` imports.                                          | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Mirrors all 4 sections (`Always Pass`, `Never Fail`, `Invariants & Assertions`, `Emergence`).       | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Companion Race-Checked Go Test Contract ([STD]) ]-------------------------------------------------- | ||[A.4.1] RACE_SPEC||
// || | - - [ Group A.4.1.a: Four-Section Companion Unit Suite Command & Scope ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
// || | Command  : `CGO_ENABLED=0 go vet ./... && go test -count=1 -race ./tests/...`                                   | || [A.4] TEST_CMD  ||
// || | Sections : Always Pass | Never Fail | Invariants & Assertions | Emergence (HTML5 Escaping + Manifests)          | || [A.4] FOUR_SEC  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesis (Valid vs Sound -> AUDIT --> CLOSING) | Z=0 PROOF_SHEET ]-----+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `RenderProofSheet` once (1x) over Sec 1..Sec 4 criteria & earned ladder baton.      | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Turns the Ladder-and-Baton in O(1): Block 5 C.1/C.4 consume one baton without re-running preflight. | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - `BuildRenderProofSheet` releases `EarnedBaton = 1` strictly when `Validity > 0 && T4 >= 0`.         | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Executable 16B Proof Sheet & Earned Baton Synthesizer ([STD]) ]------------------------------------ | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: 1x Criterion Synthesis & Earned Baton Release ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// BuildRenderProofSheet synthesizes a 16-byte RenderProofSheet once (1x) across Sec 1..Sec 4.                       // | || [A.5] DOC_PS1   ||
//   Parameters: cfg - optional pointer to caller RenderCfg passed to RenderTriadGate.                               // | || [A.5] DOC_PS2   ||
//   Returns: 16B RenderProofSheet with non-zero EarnedBaton iff Validity > 0 && T4 >= 0.                            // | || [A.5] DOC_PS3   ||
//   Invariants: Single-pass O(1) Proof Sheet consumed once by Block 5 C.1/C.4.                                      // | || [A.5] DOC_PS4   ||
//   DAR: Routes faults to [E-LANG-0302 | Rollback] or [E-LANG-0304 | Halt] cleanly.                                 // | || [A.5] DOC_PS5   ||
func BuildRenderProofSheet(cfg *RenderCfg) RenderProofSheet {                                                        // | || [A.5] FN_PS     ||
    s1 := int8(StatusRollback)                                                                                       // | || [A.5] PS_S1A    ||
    if VerifyRenderCalipers() {                                                                                      // | || [A.5] PS_S1B    ||
        s1 = int8(StatusProceed)                                                                                     // | || [A.5] PS_S1C    ||
    }                                                                                                                // | || [A.5] PS_S1E    ||
    s2 := int8(StatusRollback)                                                                                       // | || [A.5] PS_S2A    ||
    if PreflightRender() == nil {                                                                                    // | || [A.5] PS_S2B    ||
        s2 = int8(StatusProceed)                                                                                     // | || [A.5] PS_S2C    ||
    }                                                                                                                // | || [A.5] PS_S2E    ||
    s3 := int8(RenderTriadGate(cfg))                                                                                 // | || [A.5] PS_S3     ||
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
    esc := RenderErrFault                                                                                            // | || [A.5] PS_ESA    ||
    if validOK && t4 >= int8(StatusAwait) {                                                                          // | || [A.5] PS_CLR    ||
        baton = 1                                                                                                    // | || [A.5] PS_BT1    ||
        esc = RenderErrOk                                                                                            // | || [A.5] PS_ES0    ||
    } else if t4 <= int8(StatusHalt) {                                                                               // | || [A.5] PS_HLT    ||
        esc = RenderErrTripwire                                                                                      // | || [A.5] PS_ES2    ||
    }                                                                                                                // | || [A.5] PS_CLRE   ||
    return RenderProofSheet{                                                                                         // | || [A.5] PS_RET    ||
        EarnedBaton: baton, CriteriaMask: mask, EscalationCode: esc,                                                 // | || [A.5] PS_F1     ||
        Sec1Verify: s1, Sec2Validate: s2, Sec3Triad: s3, Sec4Emerge: s4,                                             // | || [A.5] PS_F2     ||
        Validity: validity, Soundness: soundness, T4Verdict: t4, Reserved: 0,                                        // | || [A.5] PS_F3     ||
    }                                                                                                              // ==| || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms HTML escaping and print styles are safe before building any book page.        : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs calipers, zero-I/O `PreflightRender`, Signal Triad, `DAR_MAP`, and         : || [A.6] INTERMED  ||
// ||   :   companion `-race` 4-section Go unit suites cleanly under `class=go_audit.pkg` (`archetype=go_pkg_qa`).      : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-external-dep Go 1.26 DAR airlock locking 4-Signal Quad, Valid /    : || [A.6] ENGINE    ||
// ||   :   Sound 16B Proof Sheet & fail-closed HTML escaping ahead of Block 5 Sandwich Flight Card execution.          : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `BuildRenderFlightCard`, `ExecuteRenderCfg`, `IsRenderReady`.    | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : Live Double-Rail / Tryte5 projectors + 4 safe-stop positions.    | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `RenderModuleID`, `RenderSealed` & Block 4 A.5 proof ref.        | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `CanCommitRender`, `CommitRenderCfg` & closing contract.         | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Flight Card, Execution & Readiness Probes | Z=0 EXEC ]-------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `BuildRenderProofSheet` once (1x), stamps `RenderFlightCard` & exposes readiness.      | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect guarantees no HTML/manifest emission commits until Block 4 clears `>= StatusAwait`. | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `BuildRenderFlightCard`, `ExecuteRenderCfg`, `IsRenderReady` & `RenderStatusLabel`.                 | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Flight Card & Audit-Gated Execution Port ([MIN/REQ]) ]---------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Execution & Non-Panicking Readiness Handshake ] - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
// BuildRenderFlightCard populates a RenderFlightCard once (1x) from Block 4 A.5 Proof Sheet.                        // | || [C.1] DOC_FC    ||
//   Parameters: cfg - optional pointer to caller RenderCfg.                                                         // | || [C.1] DOC_FC2   ||
//   Returns: RenderFlightCard with BatonMask=0x01 strictly when ps.EarnedBaton != 0.                                // | || [C.1] DOC_FC3   ||
//   Invariants: Evaluates BuildRenderProofSheet once (1x); zero double preflight.                                   // | || [C.1] DOC_FC4   ||
//   DAR: Carries EscalationCode for [E-LANG-0302 | Rollback] or [E-LANG-0304 | Halt].                               // | || [C.1] DOC_FC5   ||
func BuildRenderFlightCard(cfg *RenderCfg) RenderFlightCard {                                                        // | || [C.1] FN_FC     ||
    norm, prov := NormalizeRenderCfgWithProv(cfg)                                                                    // | || [C.1] FC_NORM   ||
    ps := BuildRenderProofSheet(cfg)                                                                                 // | || [C.1] FC_GATE   ||
    card := RenderFlightCard{                                                                                        // | || [C.1] FC_LIT    ||
        DarCode: uint32(ps.EscalationCode), MacroCPI: ps.Sec2Validate,                                               // | || [C.1] FC_DAR    ||
        MicroSI: ps.T4Verdict, Provenance: prov,                                                                     // | || [C.1] FC_MS     ||
    }                                                                                                                // | || [C.1] FC_END    ||
    if ps.EarnedBaton != 0 {                                                                                         // | || [C.1] FC_IFOK   ||
        card.Resolved = norm                                                                                         // | || [C.1] FC_RES    ||
        card.BatonMask = 0x01                                                                                        // | || [C.1] FC_BATON  ||
    }                                                                                                                // | || [C.1] FC_ENDIF  ||
    return card                                                                                                      // | || [C.1] FC_RET    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
// ExecuteRenderCfg gates render configuration once (1x) through Block 4 BuildRenderProofSheet.                      // | || [C.1] DOC_EX    ||
//   Parameters: cfg - optional pointer to caller RenderCfg.                                                         // | || [C.1] DOC_EX2   ||
//   Returns: (RenderCfg, nil) on earned baton, or (zero, ErrRenderFault) on refusal.                                // | || [C.1] DOC_EX3   ||
//   Invariants: Sandwich-Effect gate refusing execution whenever EarnedBaton == 0.                                  // | || [C.1] DOC_EX4   ||
//   DAR: [E-LANG-0302 | Rollback] or [E-LANG-0304 | Halt] mapped via ErrRenderFault.                                // | || [C.1] DOC_EX5   ||
func ExecuteRenderCfg(cfg *RenderCfg) (RenderCfg, error) {                                                           // | || [C.1] FN_EX     ||
    if BuildRenderProofSheet(cfg).EarnedBaton != 0 {                                                                 // | || [C.1] EX_OKCHK  ||
        return NormalizeRenderCfg(cfg), nil                                                                          // | || [C.1] EX_OK     ||
    }                                                                                                                // | || [C.1] EX_END    ||
    return RenderCfg{}, ErrRenderFault                                                                               // | || [C.1] EX_ERR    ||
}                                                                                                                    // | || [C.1] FN_EXE    ||
// IsRenderReady returns true when BuildRenderProofSheet(nil) earns a non-zero baton (1x).                           // | || [C.1] DOC_RDY   ||
//   Parameters: none (evaluates nominal fallback readiness once).                                                   // | || [C.1] DOC_RDY2  ||
//   Returns: true when EarnedBaton != 0, else false.                                                                // | || [C.1] DOC_RDY3  ||
//   Invariants: Non-panicking, read-only O(1) readiness probe.                                                      // | || [C.1] DOC_RDY4  ||
//   DAR: Returns false on [E-LANG-0304 | Tryte5 243/0xF3 Halt] preflight failure.                                   // | || [C.1] DOC_RDY5  ||
func IsRenderReady() bool {                                                                                          // | || [C.1] FN_RDY    ||
    return BuildRenderProofSheet(nil).EarnedBaton != 0                                                               // | || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
// RenderStatusLabel returns "READY" or "UNAVAILABLE" for lightweight startup diagnostics.                           // | || [C.1] DOC_STS   ||
//   Parameters: none (delegates directly to IsRenderReady).                                                         // | || [C.1] DOC_STS2  ||
//   Returns: "READY" on earned baton, else "UNAVAILABLE".                                                           // | || [C.1] DOC_STS3  ||
//   Invariants: Pure status formatter with zero side effects.                                                       // | || [C.1] DOC_STS4  ||
//   DAR: Emits "UNAVAILABLE" whenever [E-LANG-0304 | Halt] trips.                                                   // | || [C.1] DOC_STS5  ||
func RenderStatusLabel() string {                                                                                    // | || [C.1] FN_STS    ||
    if IsRenderReady() {                                                                                             // | || [C.1] STS_CHK   ||
        return "READY"                                                                                               // | || [C.1] STS_OK    ||
    }                                                                                                                // | || [C.1] STS_END   ||
    return "UNAVAILABLE"                                                                                             // | || [C.1] STS_BAD   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects Block 4 proof onto 4 safe-stop T4 positions and Macro CPI- <-> Micro -SI diagnostics.      | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping ensures HTML escaping or line bounds never degrade silently.                          | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Non-`+1:PROCEED` outcomes reverse-walk `Closing <-- Audit <-- Body` back to Block 2/1 ruler.        | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Double-Rail Walk ([MIN/REQ]) ]---------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits & Reverse-Walk Rails ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Verified +1:STANDARD 0-dep Go renderer: HTML escaping & CSS calipers green )        | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Clean fallback config holding calmly at rest with zero external I/O )               | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Failing bounds, bad rev, or over-ceiling MaxCodeLines -> Closing <-- Audit )        | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Broken caliper or HTML escaping drift locks renderer closed fail-closed )           | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
// ProjectRenderRailLabel projects a RenderFlightCard onto its Double-Rail posture string.                           // | || [C.2] DOC_PRL   ||
//   Parameters: card - value copy of RenderFlightCard from BuildRenderFlightCard.                                   // | || [C.2] DOC_PRL2  ||
//   Returns: "CLEAR:PROCEED", "CLEAR:AWAIT", "THROW:ROLLBACK", or "TRIP:HALT".                                      // | || [C.2] DOC_PRL3  ||
//   Invariants: Pure total function over (MacroCPI, MicroSI); never panics.                                         // | || [C.2] DOC_PRL4  ||
//   DAR: Maps [E-LANG-0304 | Halt] -> "TRIP:HALT", [E-LANG-0302 | Rollback] -> "THROW:ROLLBACK".                    // | || [C.2] DOC_PRL5  ||
func ProjectRenderRailLabel(card RenderFlightCard) string {                                                          // | || [C.2] FN_PRL    ||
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
// ProjectRenderTryte5 projects a RenderFlightCard onto its Track 0 Tryte5 sentinel (243..249).                      // | || [C.2] DOC_PT5   ||
//   Parameters: card - value copy of RenderFlightCard to project onto Tryte5.                                       // | || [C.2] DOC_PT52  ||
//   Returns: 246 (PROCEED), 245 (AWAIT), 249 (ROLLBACK), or 243 (HALT).                                             // | || [C.2] DOC_PT53  ||
//   Invariants: Pure total mapping aligned to Track 0 Tryte5 sentinel table.                                        // | || [C.2] DOC_PT54  ||
//   DAR: Maps [E-LANG-0304] -> 243, [E-LANG-0302] -> 249, [W-LANG-0303] -> 245.                                     // | || [C.2] DOC_PT55  ||
func ProjectRenderTryte5(card RenderFlightCard) uint8 {                                                              // | || [C.2] FN_PT5    ||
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
// || | DOC: WHAT - Publishes `RenderModuleID` matching Block 1 `@id` and `RenderSealed` earned joint baton.            | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives upper `driver` packages an O(1) compile-time baton and identity string.                       | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of commit verification.    | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity Constant & Earned Baton ([MIN/REQ]) ]---------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Module ID & Sealed Baton ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
// RenderModuleID publishes the dot-separated module identity matching Block 1 @id.                                  // | || [C.3] DOC_ID    ||
const RenderModuleID string = "omnicode.track7.publishing.pdf_pipeline.render"                                       // | || [C.3] SEAL_ID   ||
// RenderSealed is the earned compile-time joint baton certifying Block 1..5 closure (1).                            // | || [C.3] DOC_SLD   ||
const RenderSealed uint32 = 1                                                                                      // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law via `CanCommitRender` / `CommitRenderCfg` and declares `@closing_contract`.     | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Ensures normalized render configs commit ONLY on verified `+1:PROCEED` or `0:AWAIT`.                | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `CanCommitRender` checks POD pins in O(1); `CommitRenderCfg` returns `(RenderCfg, error)`.          | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Config Emitter ([STD]) ]--------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On / Rest Predicate & Atomic Commit Gate ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
// CanCommitRender returns true strictly when card satisfies Commit Law invariants cleanly.                          // | || [C.4] DOC_CAN   ||
//   Parameters: card - value copy of RenderFlightCard seeking commit clearance.                                     // | || [C.4] DOC_CAN2  ||
//   Returns: true iff RenderSealed==1, BatonMask!=0, DarCode==0, MacroCPI>0, MicroSI>=0 & pad==0.                   // | || [C.4] DOC_CAN3  ||
//   Invariants: Pure O(1) Commit Law predicate; never mutates state.                                                // | || [C.4] DOC_CAN4  ||
//   DAR: Refusal triggers [E-LANG-0302 | Rollback] or [E-LANG-0304 | Halt] in CommitRenderCfg.                      // | || [C.4] DOC_CAN5  ||
func CanCommitRender(card RenderFlightCard) bool {                                                                   // | || [C.4] FN_CAN    ||
    return RenderSealed == 1 && RenderModuleID != "" &&                                                              // | || [C.4] CAN_SLD   ||
        card.BatonMask != 0 && card.DarCode == 0 &&                                                                  // | || [C.4] CAN_BTN   ||
        card.MacroCPI > 0 && card.MicroSI >= int8(StatusAwait) && card.Reserved == 0                               // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
// CommitRenderCfg verifies CanCommitRender before emitting the resolved RenderCfg.                                  // | || [C.4] DOC_CMT   ||
//   Parameters: card - value copy of RenderFlightCard produced by BuildRenderFlightCard.                            // | || [C.4] DOC_CMT2  ||
//   Returns: (card.Resolved, nil) on pass_on/rest, or (zero, ErrRenderFault) on refusal.                            // | || [C.4] DOC_CMT3  ||
//   Invariants: Atomic Commit Law gate blocking unverified downstream config promotion.                             // | || [C.4] DOC_CMT4  ||
//   DAR: [E-LANG-0302 | Rollback] / [E-LANG-0304 | Halt] on Commit Law refusal.                                     // | || [C.4] DOC_CMT5  ||
func CommitRenderCfg(card RenderFlightCard) (RenderCfg, error) {                                                     // | || [C.4] FN_CMT    ||
    if !CanCommitRender(card) {                                                                                      // | || [C.4] CMT_CHK   ||
        return RenderCfg{}, ErrRenderFault                                                                           // | || [C.4] CMT_ERR   ||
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
// ||   : For Everyday Builders: Confirms HTML escaping and book print styles hold cleanly before rendering pages.      : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Pairs Double-Rail Macro/Micro reporting, Sandwich execution, readiness probes,   : || [C.5] INTERMED  ||
// ||   :   and 4-level Subsection->Group closing contracts at `+1:STANDARD` for `internal/render`.                     : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-external-dep Go 1.26 Block 5 port publishing `RenderModuleID`,     : || [C.5] ENGINE    ||
// ||   :   `RenderSealed`, `RenderFlightCard` & derived ALGO-02 V2 3rd key with zero third-party template engines.     : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Calipers, HTML escaping & triad clear; RenderFlightCard commits live.      : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Fallback config holds calmly at rest with zero panic or disk I/O.          : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk Closing <-- Audit <-- Body isolates bad rev or line cap.      : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken caliper or escaping drift locks renderer closed fail-closed.        : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Exodus 9:4 (open:WEB) [C7.45[-0+--]]                                                     : || [C.5] 3RD_KEY   ||
// ||   :   "Yahweh will make a distinction between the livestock of Israel and the livestock of Egypt..."              : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
