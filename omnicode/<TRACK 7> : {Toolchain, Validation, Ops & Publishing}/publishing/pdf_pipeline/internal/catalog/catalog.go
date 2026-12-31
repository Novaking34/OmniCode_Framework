// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | TRACK 7 PDF PIPELINE CATALOG           | [Z:+1] METADATA || [Z:+1] METADATA ||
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
// || | @file          <TRACK 7>/publishing/pdf_pipeline/internal/catalog/catalog.go                                    | || [M.1] FILE      ||
// || | @id            omnicode.track7.publishing.pdf_pipeline.catalog                                                  | || [M.2] ID        ||
// || | @group         track7.publishing.pdf_pipeline                                                                   | || [M.2] GROUP     ||
// || | @layer         Track 7 Layer 2 (Rank 2) - Multi-Volume Repository Discovery & Taxonomy Classifier               | || [M.2] LAYER     ||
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
// || | @role          Discover Repo Files, Enforce Secret Quarantine & Classify Volumes 00..07 + Chapters 00..28       | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rank 2 Publishing Catalog Package)                | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Go 1.26 stdlib-only | CGO_ENABLED=0 | static_binary                                  | || [M.5] PROFILE   ||
// || | @scale         O(N) deterministic lexical filesystem walk across clean-room omnicode/ and legacy root tracks    | || [M.5] SCALE     ||
// || | @format        go_vault_package                                                                                 | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> Option A 143+1 LF = 144 B                                 | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=16 | IDEAL=64 | MAX=256                                                     | || [EXT] ENVELOPE  ||
// || | @tags          domain:docs class:go_metadata.pkg schema_tier:standard zero_deps:true                            | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: Go 1.26 stdlib + repo tree | out: internal/render + internal/driver + tests/unit             | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; 4-level Sub->Group).     | || [M.6] INVAR 1   ||
// || |                2. Strictly quarantines .env*, cipher.rs, _INCOMING/, _PHONE_REVIEW/, .git/, target/ & binaries. | || [M.6] INVAR 2   ||
// || |                3. Indexes both clean-room omnicode/ (Tracks 0..7 + 5-Vol Library) and legacy root manuals.      | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Jeremiah 5:20                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "Declare this in the house of Jacob, and publish it in Judah, saying,"                                      : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Jeremiah 50:2                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "Declare you among the nations and publish, and set up a standard; publish, and don't conceal..."           : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C78.124[000+0]] (Jeremiah 5:20) | [C82.242[+++++]] (Jeremiah 50:2) dual-witness               : || [Z:-1] ANCHOR   ||
// ||   : @principle     Clear chapter cataloging publishes ordered architecture while keeping sovereign secrets sealed : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:693bc19de74e9128d47ce672:77753d075dbad6baf8cf38b03511332a3354c158104d4488      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Sorts every readable OmniCode source and documentation file into clear Volumes and   : || [M.8] HUMAN     ||
// ||   :     NotebookLM chapters while automatically keeping private secrets and build junk out of published books.    : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Provides `Volumes()`, `Chapters()`, `IsQuarantinedPath()`, `ClassifyPath()`,   : || [M.8] INTERMED  ||
// ||   :     and `DiscoverRepositoryFiles()` in pure Go 1.26 stdlib with deterministic lexical sorting.                : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Replaces Python taxonomy tables with an Option A 5-Block Go package   : || [M.8] ENGINE    ||
// ||   :     covering both clean-room `omnicode/` Tracks 0..7 + 5-Volume Library and archival root `<TRACK 0..5>`.     : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=go_metadata.pkg | modules=10 | tags=24 | seal=V2 | no_leak=true                  : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, taxonomy quarantine boundary & V2 witness locked; yielding Static Hemisphere X to Block 2.          : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | PDF Catalog Intake, Pins & PODs   | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Pkg/Doc | O.2 Stdlib | O.3 Pins/Prov | O.4 Types/Card | O.5 Model | O.6 Gate    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Catalog Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-------------------+ || [REQ] O.0 INDEX ||
// || | - [class]  go_opening.pkg : Zero-dep Go 1.26 repository discovery, quarantine & Volume/Chapter catalog package. | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Package & GoDoc     : Package doc comment + `package catalog` (zero orphan preamble).      | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Stdlib Firewall     : Strictly Go standard library (`bytes`, `errors`, `io/fs`, `os`...).  | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Pins & Provenance   : Rev 5, byte ceilings, volume/chapter counts & 2-bit provenance tags. | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     T4, Records & Proof : `VolumeDef`, `ChapterDef`, `FileEntry`, `FlightCard` & 16B Proof.    | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Package Declaration & Dual-Audience GoDoc | Z=0 THRESHOLD ]--------------------------------------------+ || [O.1] PKG_DOC   ||
// || | DOC: WHAT - Declares `package catalog` with GoDoc attached cleanly inside Block 2 (zero orphan preamble).       | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Block 1 pure comments so Go compiler and doc tools parse package metadata reliably.           | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses 4-space Option A indentation (`0` hard tabs) and plain `//` GoDoc lines before rails.          | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Package GoDoc & Declaration ([MIN/REQ]) ]---------------------------------------------------------- | || [O.1.1] PKG_STD ||
// || | - - [ Group O.1.1.a: Package Header Comment & Identifier ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
// Package catalog discovers OmniCode repository files, enforces sovereign secret quarantine,                        // | || [O.1] PKG_DOC1  ||
// and classifies clean-room omnicode/ and legacy tracks into Volumes 00..07 & Chapters 00..28.                      // | || [O.1] PKG_DOC2  ||
package catalog                                                                                                      // | || [O.1] PKG_DECL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-CGO & Zero-External-Dep Stdlib Firewall | Z=0 FIREWALL ]------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Restricts imports exclusively to Go's built-in standard library (`bytes`..`strings`).               | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates third-party supply-chain drift and keeps `CGO_ENABLED=0` static binaries reproducible.   | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Forbids `import "C"` and dotted remote module paths across every Track 7 Go publishing package.     | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Library Import Block ([MIN/REQ]) ]-------------------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Stdlib-Only Import List ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
import (                                                                                                             // | || [O.2] IMP_OPEN  ||
    "bytes"                                                                                                          // | || [O.2] IMP_BYTES ||
    "errors"                                                                                                         // | || [O.2] IMP_ERR   ||
    "io/fs"                                                                                                          // | || [O.2] IMP_FS    ||
    "os"                                                                                                             // | || [O.2] IMP_OS    ||
    "path/filepath"                                                                                                  // | || [O.2] IMP_PATH  ||
    "sort"                                                                                                           // | || [O.2] IMP_SORT  ||
    "strings"                                                                                                        // | || [O.2] IMP_STR   ||
)                                                                                                                    // | || [O.2] IMP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Revision, Volume/Chapter Counts, Ceilings & Provenance Pins | Z=0 PINS ]---------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, width ladder, file-size bounds, 8 Volumes / 29 Chapters counts & 2-bit provenance.     | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Separates static compile-time axioms cleanly from Block 3 logic and Block 4 caliper checks.         | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Typed Go constants verified non-destructively by `VerifyCatalogCalipers()` in Block 4.              | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ABI, Corridor, Taxonomy & Provenance Constants ([MIN/REQ]) ]--------------------------------------- | || [O.3.1] CONSTS  ||
// || | - - [ Group O.3.1.a: Revision, Envelope, Taxonomy & DAR Error Pins ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
// CatalogInterfaceRev locks the canonical OmniCode ABI revision across Go publishing units.                         // | || [O.3] DOC_REV   ||
const CatalogInterfaceRev uint32 = 5                                                                               // ==| || [PIN] REV=5     ||
// CatalogMinFileBytes is the survival minimum per-file text read ceiling (1 KiB).                                   // | || [O.3] DOC_MINB  ||
const CatalogMinFileBytes int64 = 1024                                                                               // | || [PIN] MIN_B     ||
// CatalogIdealFileBytes is the default per-file text read ceiling (4 MiB).                                          // | || [O.3] DOC_IDLB  ||
const CatalogIdealFileBytes int64 = 4 * 1024 * 1024                                                                  // | || [DFLT] IDL_B    ||
// CatalogMaxFileBytes is the inclusive upper per-file text ceiling (32 MiB).                                        // | || [O.3] DOC_MAXB  ||
const CatalogMaxFileBytes int64 = 32 * 1024 * 1024                                                                   // | || [PIN] MAX_B     ||
// CatalogVolumeCount locks the canonical volume count across Volumes 00..07 (8).                                    // | || [O.3] DOC_VC    ||
const CatalogVolumeCount uint32 = 8                                                                                  // | || [PIN] VOLS=8    ||
// CatalogChapterCount locks the canonical chapter count across Chapters 00..28 (29).                                // | || [O.3] DOC_CC    ||
const CatalogChapterCount uint32 = 29                                                                                // | || [PIN] CHAPS=29  ||
// CatalogBinarySniffBytes bounds initial byte inspection for NUL binary detection (1024 B).                         // | || [O.3] DOC_SNIF  ||
const CatalogBinarySniffBytes int = 1024                                                                             // | || [PIN] SNIF=1024 ||
// CatalogProvFallback marks a field populated from elastic fallback defaults (0b01).                                // | || [O.3] DOC_PFB   ||
const CatalogProvFallback uint8 = 1                                                                                  // | || [PROV] FALLBACK ||
// CatalogProvExplicit marks a field supplied explicitly by the caller (0b10).                                       // | || [O.3] DOC_PEX   ||
const CatalogProvExplicit uint8 = 2                                                                                  // | || [PROV] EXPLICIT ||
// CatalogErrOk marks a clean zero-error Track 7 diagnostic code (0).                                                // | || [O.3] DOC_E0    ||
const CatalogErrOk uint16 = 0                                                                                        // | || [ERR] OK=0      ||
// CatalogErrFault marks a recoverable validation or bounds fault [E-LANG-0302] (1).                                 // | || [O.3] DOC_E1    ||
const CatalogErrFault uint16 = 1                                                                                     // | || [ERR] FAULT=1   ||
// CatalogErrTripwire marks a fail-closed preflight tripwire halt [E-LANG-0304] (2).                                 // | || [O.3] DOC_E2    ||
const CatalogErrTripwire uint16 = 2                                                                                // ==| || [ERR] TRIP=2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Domain Ontology, Quad-State T4 Type, Catalog Records & Flight Card | Z=0 ONTOLOGY ]--------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `CatalogStatus`, `VolumeDef`, `ChapterDef`, `FileEntry`, `CatalogCfg`, Card & 16B Proof.    | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Plain value structs mirror C/Rust POD contracts without hidden global state or external deps.       | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Signed `int8` T4 states (`+1/0/-1/-2`) pair 1:1 with Macro CPI- / Micro -SI flight-card telemetry.  | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Quad-State Enum, Publication Records & Flight Card ([STD]) ]--------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: Value-Typed T4 Status, Publication Records & Proof Sheet ] - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
// CatalogStatus models the four OmniCode T4 states (+1, 0, -1, -2/NULL) in Go.                                      // | || [O.4] DOC_ST    ||
type CatalogStatus int8                                                                                              // | || [O.4] ST_DEF    ||
const (                                                                                                              // | || [O.4] ST_OPEN   ||
    // StatusProceed (+1:PROCEED) indicates nominal bounds and validation passed cleanly.                            // | || [O.4] ST_D1     ||
    StatusProceed CatalogStatus = 1                                                                                // ==| || [+1] PROCEED    ||
    // StatusAwait (0:AWAIT) indicates safe fallback or standing equilibrium is active.                              // | || [O.4] ST_D2     ||
    StatusAwait CatalogStatus = 0                                                                                    // | || [0] AWAIT       ||
    // StatusRollback (-1:ROLLBACK) indicates out-of-range input or recoverable fault caught.                        // | || [O.4] ST_D3     ||
    StatusRollback CatalogStatus = -1                                                                                // | || [-1] ROLLBACK   ||
    // StatusHalt (NULL:HALT) indicates an invariant tripwire tripped fail-closed (-2).                              // | || [O.4] ST_D4     ||
    StatusHalt CatalogStatus = -2                                                                                    // | || [NULL] HALT     ||
)                                                                                                                    // | || [O.4] ST_END    ||
// VolumeDef describes one track-level manual volume grouping one or more bounded chapters.                          // | || [O.4] DOC_VD    ||
type VolumeDef struct {                                                                                              // | || [O.4] VD_DEF    ||
    // ID is the short volume key (e.g. "VOL 00" .. "VOL 07").                                                       // | || [O.4] VD_F1     ||
    ID string                                                                                                        // | || [POD] VD_ID     ||
    // Slug is the filesystem-safe volume stem.                                                                      // | || [O.4] VD_F2     ||
    Slug string                                                                                                      // | || [POD] VD_SLUG   ||
    // Filename is the canonical PDF filename for this volume manual.                                                // | || [O.4] VD_F3     ||
    Filename string                                                                                                  // | || [POD] VD_FILE   ||
    // Title is the human-readable volume cover title.                                                               // | || [O.4] VD_F4     ||
    Title string                                                                                                     // | || [POD] VD_TITLE  ||
    // Track identifies the OmniCode track or library subsystem represented.                                         // | || [O.4] VD_F5     ||
    Track string                                                                                                     // | || [POD] VD_TRACK  ||
    // Subtitle summarizes the technical coverage of the volume.                                                     // | || [O.4] VD_F6     ||
    Subtitle string                                                                                                  // | || [POD] VD_SUB    ||
    // Witness pins the foundational Scripture reference printed on the volume cover.                                // | || [O.4] VD_F7     ||
    Witness string                                                                                                   // | || [POD] VD_WIT    ||
    // Description provides the multi-sentence cover overview paragraph.                                             // | || [O.4] VD_F8     ||
    Description string                                                                                               // | || [POD] VD_DESC   ||
    // Chapters lists ordered ChapterDef IDs belonging to this volume.                                               // | || [O.4] VD_F9     ||
    Chapters []string                                                                                                // | || [POD] VD_CHS    ||
}                                                                                                                    // | || [POD] END_VD    ||
// ChapterDef describes one bounded NotebookLM chapter module mapped to a parent volume.                             // | || [O.4] DOC_CD    ||
type ChapterDef struct {                                                                                             // | || [O.4] CD_DEF    ||
    // ID is the short chapter key (e.g. "CH 00" .. "CH 28").                                                        // | || [O.4] CD_F1     ||
    ID string                                                                                                        // | || [POD] CD_ID     ||
    // VolumeID links this chapter back to its parent VolumeDef ID.                                                  // | || [O.4] CD_F2     ||
    VolumeID string                                                                                                  // | || [POD] CD_VOL    ||
    // Slug is the filesystem-safe chapter stem.                                                                     // | || [O.4] CD_F3     ||
    Slug string                                                                                                      // | || [POD] CD_SLUG   ||
    // Filename is the canonical PDF filename for this chapter.                                                      // | || [O.4] CD_F4     ||
    Filename string                                                                                                  // | || [POD] CD_FILE   ||
    // Title is the chapter cover title.                                                                             // | || [O.4] CD_F5     ||
    Title string                                                                                                     // | || [POD] CD_TITLE  ||
    // Subtitle summarizes chapter modules and boundaries.                                                           // | || [O.4] CD_F6     ||
    Subtitle string                                                                                                  // | || [POD] CD_SUB    ||
    // Prompt supplies the recommended NotebookLM study question.                                                    // | || [O.4] CD_F7     ||
    Prompt string                                                                                                    // | || [POD] CD_PROMPT ||
}                                                                                                                    // | || [POD] END_CD    ||
// FileEntry captures metadata and text/summary payload for one cataloged repository file.                           // | || [O.4] DOC_FE    ||
type FileEntry struct {                                                                                              // | || [O.4] FE_DEF    ||
    // RelPath is the forward-slash path relative to the repository root.                                            // | || [O.4] FE_F1     ||
    RelPath string                                                                                                   // | || [POD] FE_REL    ||
    // FullPath is the absolute path on disk.                                                                        // | || [O.4] FE_F2     ||
    FullPath string                                                                                                  // | || [POD] FE_FULL   ||
    // Filename is the base filename without directory prefix.                                                       // | || [O.4] FE_F3     ||
    Filename string                                                                                                  // | || [POD] FE_NAME   ||
    // Extension is the lowercase file extension including leading dot.                                              // | || [O.4] FE_F4     ||
    Extension string                                                                                                 // | || [POD] FE_EXT    ||
    // TopDir is the leading repository directory component (empty for root files).                                  // | || [O.4] FE_F5     ||
    TopDir string                                                                                                    // | || [POD] FE_TOP    ||
    // ChapterID assigns this file to one canonical ChapterDef ID.                                                   // | || [O.4] FE_F6     ||
    ChapterID string                                                                                                 // | || [POD] FE_CH     ||
    // IsBinary records whether the file was classified as binary or oversized.                                      // | || [O.4] FE_F7     ||
    IsBinary bool                                                                                                    // | || [POD] FE_BIN    ||
    // Lines records total text line count (1 for binary summary markers).                                           // | || [O.4] FE_F8     ||
    Lines int                                                                                                        // | || [POD] FE_LINES  ||
    // Words records whitespace-separated word count.                                                                // | || [O.4] FE_F9     ||
    Words int                                                                                                        // | || [POD] FE_WORDS  ||
    // Bytes records exact file size in bytes from os.Stat.                                                          // | || [O.4] FE_F10    ||
    Bytes int64                                                                                                      // | || [POD] FE_BYTES  ||
    // Content holds the UTF-8 source text or concise binary artifact placeholder.                                   // | || [O.4] FE_F11    ||
    Content string                                                                                                   // | || [POD] FE_TEXT   ||
}                                                                                                                    // | || [POD] END_FE    ||
// CatalogCfg holds ABI version and file-discovery bounds in a plain value struct.                                   // | || [O.4] DOC_CF    ||
type CatalogCfg struct {                                                                                             // | || [O.4] CF_DEF    ||
    // VersionTag identifies the ABI revision (expected: CatalogInterfaceRev).                                       // | || [O.4] CF_FD1    ||
    VersionTag uint32                                                                                                // | || [POD] VERSION   ||
    // MaxFileBytes bounds maximum single-file bytes read into memory as text.                                       // | || [O.4] CF_FD2    ||
    MaxFileBytes int64                                                                                               // | || [POD] MAX_BYTES ||
    // IncludeBinaries controls whether binary files appear as placeholder cards.                                    // | || [O.4] CF_FD3    ||
    IncludeBinaries bool                                                                                             // | || [POD] INC_BIN   ||
}                                                                                                                    // | || [POD] END_CF    ||
// CatalogFlightCard captures Block 5 Sandwich execution state & dual-rail telemetry.                                // | || [O.4] DOC_FC    ||
type CatalogFlightCard struct {                                                                                      // | || [O.4] FC_DEF    ||
    // Resolved holds the validated normalized configuration emitted by Block 3.                                     // | || [O.4] FC_F1     ||
    Resolved CatalogCfg                                                                                              // | || [POD] RESOLVED  ||
    // BatonMask records earned readiness bits (`0x01` when Block 4 triad clears).                                   // | || [O.4] FC_F2     ||
    BatonMask uint32                                                                                                 // | || [POD] BATON     ||
    // DarCode stores 0 on clean pass or a non-zero fault class when rolled back/halted.                             // | || [O.4] FC_F3     ||
    DarCode uint32                                                                                                   // | || [POD] DAR       ||
    // MacroCPI tracks outer ground clarity (`+1`, `0`, `-1`, `-2`).                                                 // | || [O.4] FC_F4     ||
    MacroCPI int8                                                                                                    // | || [POD] MACRO     ||
    // MicroSI tracks inner package verdict (`+1`, `0`, `-1`, `-2`).                                                 // | || [O.4] FC_F5     ||
    MicroSI int8                                                                                                     // | || [POD] MICRO     ||
    // Provenance records whether inputs came from fallback (1) or explicit caller (2).                              // | || [O.4] FC_F6     ||
    Provenance uint8                                                                                                 // | || [POD] PROV      ||
    // Reserved stays 0 to preserve explicit struct alignment symmetry across targets.                               // | || [O.4] FC_F7     ||
    Reserved uint8                                                                                                   // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
// CatalogProofSheet is a 16-byte value POD sealing Block 4 criteria & earned ladder baton.                          // | || [O.4] DOC_PS1   ||
type CatalogProofSheet struct {                                                                                      // | || [O.4] PS_DEF    ||
    // EarnedBaton is non-zero strictly when Validity > 0 and T4Verdict >= 0 (bytes 0..3).                           // | || [O.4] PS_F1     ||
    EarnedBaton uint32                                                                                               // | || [POD] PS_BATON  ||
    // CriteriaMask holds the 4-bit section pass bitmask (0x000F clean; bytes 4..5).                                 // | || [O.4] PS_F2     ||
    CriteriaMask uint16                                                                                              // | || [POD] PS_MASK   ||
    // EscalationCode maps faults to CatalogErrOk/Fault/Tripwire [E-LANG-0302..0304] (6..7).                         // | || [O.4] PS_F3     ||
    EscalationCode uint16                                                                                            // | || [POD] PS_ESC    ||
    // Sec1Verify records Section 1 Always-Pass caliper verdict (+1/-1/-2; byte 8).                                  // | || [O.4] PS_F4     ||
    Sec1Verify int8                                                                                                  // | || [POD] PS_SEC1   ||
    // Sec2Validate records Section 2 Never-Fail preflight verdict (+1/-1; byte 9).                                  // | || [O.4] PS_F5     ||
    Sec2Validate int8                                                                                                // | || [POD] PS_SEC2   ||
    // Sec3Triad records Section 3 Triad-Gate live verdict (+1/0/-1/-2; byte 10).                                    // | || [O.4] PS_F6     ||
    Sec3Triad int8                                                                                                   // | || [POD] PS_SEC3   ||
    // Sec4Emerge records Section 4 Emergence readiness verdict (+1/-1; byte 11).                                    // | || [O.4] PS_F7     ||
    Sec4Emerge int8                                                                                                  // | || [POD] PS_SEC4   ||
    // Validity records structural validity (+1 valid, -1 invalid, -2 halt; byte 12).                                // | || [O.4] PS_F8     ||
    Validity int8                                                                                                    // | || [POD] PS_VALID  ||
    // Soundness records runtime soundness (+1 full, 0 await, -1 fault; byte 13).                                    // | || [O.4] PS_F9     ||
    Soundness int8                                                                                                   // | || [POD] PS_SOUND  ||
    // T4Verdict holds the monotone meet across all four sections (+1/0/-1/-2; byte 14).                             // | || [O.4] PS_F10    ||
    T4Verdict int8                                                                                                   // | || [POD] PS_T4     ||
    // Reserved stays 0 to preserve explicit 16-byte alignment symmetry (byte 15).                                   // | || [O.4] PS_F11    ||
    Reserved uint8                                                                                                   // | || [POD] PS_PAD    ||
}                                                                                                                  // ==| || [POD] END_PS    ||
// DefaultCatalogCfg returns a nominal CatalogCfg seeded with O.3 defaults.                                          // | || [O.4] DOC_DF    ||
//   Parameters: none (reads immutable Block 2 O.3 constants).                                                       // | || [O.4] DOC_DF2   ||
//   Returns: CatalogCfg with VersionTag=5, MaxFileBytes=4 MiB & IncludeBinaries=true.                               // | || [O.4] DOC_DF3   ||
//   Invariants: Pure zero-allocation value constructor; never panics.                                               // | || [O.4] DOC_DF4   ||
//   DAR: [E-LANG-0302 | Tryte5 244/0xF4 Rollback] if mutated outside MIN..MAX corridor.                             // | || [O.4] DOC_DF5   ||
func DefaultCatalogCfg() CatalogCfg {                                                                                // | || [O.4] FN_DF     ||
    return CatalogCfg{                                                                                               // | || [O.4] DF_RET    ||
        VersionTag: CatalogInterfaceRev, MaxFileBytes: CatalogIdealFileBytes, IncludeBinaries: true,                 // | || [O.4] DF_BODY   ||
    }                                                                                                                // | || [O.4] DF_CLOSE  ||
}                                                                                                                    // | || [O.4] DF_END    ||
// ErrCatalogFault marks a catalog validation or discovery fault cleanly without panicking.                          // | || [O.4] DOC_ERR   ||
var ErrCatalogFault = errors.New("pdf catalog validation failed")                                                    // | || [O.4] ERR_VAR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Locks safe file-size limits and book structures upfront before scanning the repo.      : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Defines `VolumeDef`, `ChapterDef`, `FileEntry`, `CatalogCfg`, and `FlightCard`   : || [O.5] INTERMED  ||
// ||   :   strictly over Go stdlib so discovery and quarantine rules stay pure, fast, and `-race`-safe.                : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-external-dep Go 1.26 intake (`CGO_ENABLED=0`, 4-space Option A)    : || [O.5] ENGINE    ||
// ||   :   covering 8 Volumes / 29 Chapters across both clean-room `omnicode/` and archival root tracks.               : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=go_opening.pkg | wx_safe=true | zero_deps=true | cgo=false | python=false               : || [O.6] POSTURE   ||
// ||   : @intake_posture+ egress=false | read_only=true | no_leak=true | audience=tri                                  : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ schema_tier=standard | subsections=4 | groups=4                                              : || [O.6] POSTURE++ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Catalog Taxonomy, Quarantine & Discovery  | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] Taxonomy/Cfg | [B.2] Quarantine/Classify | [B.3] Discover | [B.4] WHY        || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] go_body.pkg : Pure repository discovery, quarantine & Volume/Chapter classification protocols.        | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Config & Taxonomy  : `ValidateCatalogCfg`, `Normalize*`, `ProtocolStatus`, Volumes/Chapters. | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Quarantine & Route : `IsQuarantinedPath`, `IsBinaryFile`, `ClassifyPath` (clean + legacy).   | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Repo Discovery     : `DiscoverRepositoryFiles` deterministic lexical filesystem walker.      | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Audience WHY   : Body boundary free of tests (Block 4) and Flight Cards (Block 5).       | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Config Guards & Volume/Chapter Taxonomy Catalog | Z=0 TAXONOMY ]------------------------------+ || [B.1] TAXONOMY  ||
// || | DOC: WHAT - Validates/normalizes `CatalogCfg` and exposes fresh copies of Volumes 00..07 & Chapters 00..28.     | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Fresh slices prevent concurrent mutation under `-race` while covering clean-room & legacy tracks.   | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - `Volumes()`, `Chapters()`, `VolumeByID()`, `ChapterByID()`, `ValidateCatalogCfg` & `ProtocolStatus`.| || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Config Validation, Normalization & Taxonomy Constructors ([MIN/REQ]) ]----------------------------- | || [B.1.1] TAX_FN  ||
// || | - - [ Group B.1.1.a: Config Corridor & Volume/Chapter Builders ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
// ValidateCatalogCfg verifies an optional CatalogCfg against Rev 5 and byte bounds cleanly.                         // | || [B.1] DOC_VC1   ||
//   Parameters: cfg - optional pointer to caller CatalogCfg (nil rejected cleanly).                                 // | || [B.1] DOC_VC2   ||
//   Returns: StatusProceed (+1) when Rev 5 and MaxFileBytes lie in corridor, else StatusRollback.                   // | || [B.1] DOC_VC3   ||
//   Invariants: Pure side-effect-free predicate; never mutates caller memory or panics.                             // | || [B.1] DOC_VC4   ||
//   DAR: [E-LANG-0302 | Tryte5 244/0xF4 Rollback] on nil, stale rev, or byte ceiling breach.                        // | || [B.1] DOC_VC5   ||
func ValidateCatalogCfg(cfg *CatalogCfg) CatalogStatus {                                                             // | || [B.1] FN_VC     ||
    if cfg == nil || cfg.VersionTag != CatalogInterfaceRev {                                                       // ==| || [B.1] VC_REV    ||
        return StatusRollback                                                                                        // | || [B.1] VC_ERR1   ||
    }                                                                                                                // | || [B.1] VC_END1   ||
    if cfg.MaxFileBytes < CatalogMinFileBytes || cfg.MaxFileBytes > CatalogMaxFileBytes {                            // | || [B.1] VC_CAP    ||
        return StatusRollback                                                                                        // | || [B.1] VC_ERR2   ||
    }                                                                                                                // | || [B.1] VC_END2   ||
    return StatusProceed                                                                                             // | || [B.1] VC_OK     ||
}                                                                                                                    // | || [B.1] FN_VCE    ||
// NormalizeCatalogCfgWithProv fills unset CatalogCfg fields and reports 2-bit provenance.                           // | || [B.1] DOC_NP1   ||
//   Parameters: cfg - optional pointer to caller CatalogCfg (nil yields default fallback).                          // | || [B.1] DOC_NP2   ||
//   Returns: (CatalogCfg, uint8) pairing normalized copy with CatalogProvFallback or Explicit.                      // | || [B.1] DOC_NP3   ||
//   Invariants: Never mutates caller memory; zero fields resolve to O.3 ideal defaults.                             // | || [B.1] DOC_NP4   ||
//   DAR: [W-LANG-0303 | Tryte5 245/0xF5 Await] distinguishes fallback vs explicit origin.                           // | || [B.1] DOC_NP5   ||
func NormalizeCatalogCfgWithProv(cfg *CatalogCfg) (CatalogCfg, uint8) {                                              // | || [B.1] FN_NP     ||
    if cfg == nil {                                                                                                  // | || [B.1] NP_NIL    ||
        return DefaultCatalogCfg(), CatalogProvFallback                                                              // | || [B.1] NP_NRET   ||
    }                                                                                                                // | || [B.1] NP_NEND   ||
    out := *cfg                                                                                                      // | || [B.1] NP_CPY    ||
    prov := CatalogProvExplicit                                                                                      // | || [B.1] NP_EXP    ||
    if out.VersionTag == 0 {                                                                                         // | || [B.1] NP_REV    ||
        out.VersionTag = CatalogInterfaceRev                                                                         // | || [B.1] NP_RVDF   ||
        prov = CatalogProvFallback                                                                                   // | || [B.1] NP_FB1    ||
    }                                                                                                                // | || [B.1] NP_RVE    ||
    if out.MaxFileBytes == 0 {                                                                                       // | || [B.1] NP_CAP    ||
        out.MaxFileBytes = CatalogIdealFileBytes                                                                     // | || [B.1] NP_CPDF   ||
        prov = CatalogProvFallback                                                                                   // | || [B.1] NP_FB2    ||
    }                                                                                                                // | || [B.1] NP_CPE    ||
    return out, prov                                                                                                 // | || [B.1] NP_RET    ||
}                                                                                                                    // | || [B.1] FN_NPE    ||
// NormalizeCatalogCfg returns a normalized CatalogCfg value discarding provenance bits.                             // | || [B.1] DOC_NC1   ||
//   Parameters: cfg - optional pointer to caller CatalogCfg.                                                        // | || [B.1] DOC_NC2   ||
//   Returns: Normalized CatalogCfg value copy.                                                                      // | || [B.1] DOC_NC3   ||
//   Invariants: Pure wrapper over NormalizeCatalogCfgWithProv; zero mutation.                                       // | || [B.1] DOC_NC4   ||
//   DAR: [E-LANG-0302 | Tryte5 244/0xF4 Rollback] checked downstream by ProtocolStatus.                             // | || [B.1] DOC_NC5   ||
func NormalizeCatalogCfg(cfg *CatalogCfg) CatalogCfg {                                                               // | || [B.1] FN_NC     ||
    out, _ := NormalizeCatalogCfgWithProv(cfg)                                                                       // | || [B.1] NC_CALL   ||
    return out                                                                                                       // | || [B.1] NC_RET    ||
}                                                                                                                    // | || [B.1] FN_NCE    ||
// ProtocolStatus evaluates T4 validation state across caller CatalogCfg and corridor bounds.                        // | || [B.1] DOC_PS1   ||
//   Parameters: cfg - optional pointer to caller CatalogCfg.                                                        // | || [B.1] DOC_PS2   ||
//   Returns: StatusProceed (+1 explicit), StatusAwait (0 fallback), or StatusRollback (-1 fault).                   // | || [B.1] DOC_PS3   ||
//   Invariants: Pure total function over CatalogCfg; zero global state or I/O.                                      // | || [B.1] DOC_PS4   ||
//   DAR: [E-LANG-0302 | Tryte5 244/0xF4 Rollback] on stale rev or byte corridor breach.                             // | || [B.1] DOC_PS5   ||
func ProtocolStatus(cfg *CatalogCfg) CatalogStatus {                                                                 // | || [B.1] FN_PS     ||
    norm, prov := NormalizeCatalogCfgWithProv(cfg)                                                                   // | || [B.1] PS_NORM   ||
    if ValidateCatalogCfg(&norm) != StatusProceed {                                                                  // | || [B.1] PS_CHK    ||
        return StatusRollback                                                                                        // | || [B.1] PS_FAIL   ||
    }                                                                                                                // | || [B.1] PS_END    ||
    if prov == CatalogProvFallback {                                                                                 // | || [B.1] PS_FB     ||
        return StatusAwait                                                                                           // | || [B.1] PS_AW     ||
    }                                                                                                                // | || [B.1] PS_FBE    ||
    return StatusProceed                                                                                           // ==| || [B.1] PS_OK     ||
}                                                                                                                    // | || [B.1] FN_PSE    ||
// Volumes returns a fresh ordered slice of all 8 canonical OmniCode manual volumes (VOL 00..07).                    // | || [B.1] DOC_VL1   ||
//   Parameters: none.                                                                                               // | || [B.1] DOC_VL2   ||
//   Returns: []VolumeDef of length CatalogVolumeCount (8).                                                          // | || [B.1] DOC_VL3   ||
//   Invariants: Allocates a fresh slice on every call so concurrent readers remain -race-safe.                      // | || [B.1] DOC_VL4   ||
//   DAR: [E-LANG-0304 | Halt] if len(Volumes()) ever drifts from CatalogVolumeCount.                                // | || [B.1] DOC_VL5   ||
func Volumes() []VolumeDef {                                                                                         // | || [B.1] FN_VOLS   ||
    return []VolumeDef{                                                                                              // | || [B.1] V_OPEN    ||
        {                                                                                                            // | || [B.1] V0_OPEN   ||
            ID: "VOL 00", Slug: "Vol00_Foundations_and_Manifest",                                                    // | || [B.1] V0_1      ||
            Filename: "OmniCode_Vol00_Foundations_and_Manifest.pdf",                                                 // | || [B.1] V0_2      ||
            Title: "Volume 00: Foundations, Manifest, BIOS & Clean-Room Library",                                    // | || [B.1] V0_3      ||
            Track: "Root, Ontological Foundations, Cognitive BIOS & 5-Vol Library",                                  // | || [B.1] V0_4      ||
            Subtitle: "Moral Bedrock, Decalogue, AGENTS.md, .agents/ BIOS & omnicode/docs",                          // | || [B.1] V0_5      ||
            Witness: "Exodus 31:18 (KJV) - Written with the finger of God",                                          // | || [B.1] V0_6      ||
            Description: "Root manifests, cognitive BIOS skills & 5-Volume OmniCode Library.",                       // | || [B.1] V0_7      ||
            Chapters: []string{"CH 00", "CH 01", "CH 25"},                                                           // | || [B.1] V0_8      ||
        },                                                                                                           // | || [B.1] V0_END    ||
        {                                                                                                            // | || [B.1] V1_OPEN   ||
            ID: "VOL 01", Slug: "Vol01_Track0_Silicon_Kernel_Manual",                                                // | || [B.1] V1_1      ||
            Filename: "OmniCode_Vol01_Track0_Silicon_Kernel_Manual.pdf",                                             // | || [B.1] V1_2      ||
            Title: "Volume 01: Track 0 - Silicon, Boot & Hardware Probes Manual",                                    // | || [B.1] V1_3      ||
            Track: "<TRACK 0> : {Silicon, Boot & Hardware Probes}",                                                  // | || [B.1] V1_4      ||
            Subtitle: "103/103 Wave-D Bedrock Headers, BIOS/UEFI Boot, Config Valves & Probes",                      // | || [B.1] V1_5      ||
            Witness: "Job 38:5 (KJV) - Who hath laid the measures thereof",                                          // | || [B.1] V1_6      ||
            Description: "Clean-room Track 0 bedrock headers, C/Rust/ASM probes & bare-metal boot.",                 // | || [B.1] V1_7      ||
            Chapters: []string{"CH 02", "CH 03"},                                                                    // | || [B.1] V1_8      ||
        },                                                                                                           // | || [B.1] V1_END    ||
        {                                                                                                            // | || [B.1] V2_OPEN   ||
            ID: "VOL 02", Slug: "Vol02_Track1_Host_Engine_Manual",                                                   // | || [B.1] V2_1      ||
            Filename: "OmniCode_Vol02_Track1_Host_Engine_Manual.pdf",                                                // | || [B.1] V2_2      ||
            Title: "Volume 02: Track 1 - Host Engine & Virtual Machine Manual",                                      // | || [B.1] V2_3      ||
            Track: "<TRACK 1> : {Host Engine & Virtual Machine}",                                                    // | || [B.1] V2_4      ||
            Subtitle: "Host Runtime, AST, AI Cortex, Causal Clock, Bytecode Lowering & DAR",                         // | || [B.1] V2_5      ||
            Witness: "Colossians 2:19 (KJV) - The whole body fitly joined together",                                 // | || [B.1] V2_6      ||
            Description: "Track 1 AST, tape ribbon, AI cortex, runtime, assembler, linter & tests.",                 // | || [B.1] V2_7      ||
            Chapters: []string{                                                                                      // | || [B.1] V2_8A     ||
                "CH 04", "CH 05", "CH 06", "CH 07", "CH 08",                                                         // | || [B.1] V2_8B     ||
                "CH 09", "CH 10", "CH 11", "CH 12", "CH 13",                                                         // | || [B.1] V2_8C     ||
            },                                                                                                       // | || [B.1] V2_8D     ||
        },                                                                                                           // | || [B.1] V2_END    ||
        {                                                                                                            // | || [B.1] V3_OPEN   ||
            ID: "VOL 03", Slug: "Vol03_Track2_Language_and_StdLib_Manual",                                           // | || [B.1] V3_1      ||
            Filename: "OmniCode_Vol03_Track2_Language_and_StdLib_Manual.pdf",                                        // | || [B.1] V3_2      ||
            Title: "Volume 03: Track 2 - OmniCode Language & Standard Library Manual",                               // | || [B.1] V3_3      ||
            Track: "<TRACK 2> : {OmniCode Language & Standard Library}",                                             // | || [B.1] V3_4      ||
            Subtitle: "Grammar, Parts of Speech, Primitive Lexicons & Core Standard Libraries",                      // | || [B.1] V3_5      ||
            Witness: "1 Corinthians 14:40 (KJV) - Let all things be done decently and in order",                     // | || [B.1] V3_6      ||
            Description: "Formal OmniCode grammar, primitive lexicons, operators & stdlib modules.",                 // | || [B.1] V3_7      ||
            Chapters: []string{"CH 14", "CH 15", "CH 16", "CH 17", "CH 18", "CH 19", "CH 20"},                       // | || [B.1] V3_8      ||
        },                                                                                                           // | || [B.1] V3_END    ||
        {                                                                                                            // | || [B.1] V4_OPEN   ||
            ID: "VOL 04", Slug: "Vol04_Track3_Storage_and_Applications_Manual",                                      // | || [B.1] V4_1      ||
            Filename: "OmniCode_Vol04_Track3_Storage_and_Applications_Manual.pdf",                                   // | || [B.1] V4_2      ||
            Title: "Volume 04: Track 3 - Storage, VFS, Scripture & Studio Interfaces Manual",                        // | || [B.1] V4_3      ||
            Track: "<TRACK 3> : {Storage, VFS & Grounded Memory}",                                                   // | || [B.1] V4_4      ||
            Subtitle: "VaultFS, Public-Domain Scripture Bedrock, Language Bridges & Studio HUD",                     // | || [B.1] V4_5      ||
            Witness: "Proverbs 24:27 (KJV) - Prepare thy work without, and make it fit for thyself",                 // | || [B.1] V4_6      ||
            Description: "Grounded storage roots, public-domain Scripture manifests & studio.",                      // | || [B.1] V4_7      ||
            Chapters: []string{"CH 21"},                                                                             // | || [B.1] V4_8      ||
        },                                                                                                           // | || [B.1] V4_END    ||
        {                                                                                                            // | || [B.1] V5_OPEN   ||
            ID: "VOL 05", Slug: "Vol05_Track4_FaithNet_and_Storage_Manual",                                          // | || [B.1] V5_1      ||
            Filename: "OmniCode_Vol05_Track4_FaithNet_and_Storage_Manual.pdf",                                       // | || [B.1] V5_2      ||
            Title: "Volume 05: Track 4 - FaithNet & Persistent Memory Manual",                                       // | || [B.1] V5_3      ||
            Track: "<TRACK 4> : {FaithNet & Sovereign Networking}",                                                  // | || [B.1] V5_4      ||
            Subtitle: "FNP/1 512B Sector Protocol, Episodic Scrolls & Persistent Memory",                            // | || [B.1] V5_5      ||
            Witness: "Psalm 119:89 (KJV) - For ever, O LORD, thy word is settled in heaven",                         // | || [B.1] V5_6      ||
            Description: "Offline-first adaptive networking and immutable episodic state scrolls.",                  // | || [B.1] V5_7      ||
            Chapters: []string{"CH 22"},                                                                             // | || [B.1] V5_8      ||
        },                                                                                                           // | || [B.1] V5_END    ||
        {                                                                                                            // | || [B.1] V6_OPEN   ||
            ID: "VOL 06", Slug: "Vol06_Track5_Infrastructure_Manual",                                                // | || [B.1] V6_1      ||
            Filename: "OmniCode_Vol06_Track5_Infrastructure_Manual.pdf",                                             // | || [B.1] V6_2      ||
            Title: "Volume 06: Track 5 - Infrastructure, Operations & Archives Manual",                              // | || [B.1] V6_3      ||
            Track: "<TRACK 5> : {Infrastructure, Operations & Archives}",                                            // | || [B.1] V6_4      ||
            Subtitle: "Systems Architecture, Logic & Algebra, CI/CD & Operational Archives",                         // | || [B.1] V6_5      ||
            Witness: "Proverbs 3:19 (KJV) - The LORD by wisdom hath founded the earth",                              // | || [B.1] V6_6      ||
            Description: "Logic specifications, 5-block architectures, and deployment archives.",                    // | || [B.1] V6_7      ||
            Chapters: []string{"CH 23", "CH 24"},                                                                    // | || [B.1] V6_8      ||
        },                                                                                                           // | || [B.1] V6_END    ||
        {                                                                                                            // | || [B.1] V7_OPEN   ||
            ID: "VOL 07", Slug: "Vol07_Track7_Toolchain_CMake_and_Publishing_Manual",                                // | || [B.1] V7_1      ||
            Filename: "OmniCode_Vol07_Track7_Toolchain_CMake_and_Publishing_Manual.pdf",                             // | || [B.1] V7_2      ||
            Title: "Volume 07: Track 7 - Toolchain, CMake House, Validator & Publishing",                            // | || [B.1] V7_3      ||
            Track: "<TRACK 7> : {Toolchain, Validation, Ops & Publishing}",                                          // | || [B.1] V7_4      ||
            Subtitle: "omnicheck, 10-Floor CMake House, infra/omni, Airlock & Open-Source-Era",                      // | || [B.1] V7_5      ||
            Witness: "Jeremiah 5:20 (KJV) - Declare this in the house of Jacob, and publish it",                     // | || [B.1] V7_6      ||
            Description: "Clean-room Track 7 validator, templates, CMake House & publishing.",                       // | || [B.1] V7_7      ||
            Chapters: []string{"CH 26", "CH 27", "CH 28"},                                                           // | || [B.1] V7_8      ||
        },                                                                                                           // | || [B.1] V7_END    ||
    }                                                                                                                // | || [B.1] V_CLOSE   ||
}                                                                                                                    // | || [B.1] FN_VOLSE  ||
// Chapters returns a fresh ordered slice of all 29 canonical NotebookLM chapters (CH 00..28).                       // | || [B.1] DOC_CH1   ||
//   Parameters: none.                                                                                               // | || [B.1] DOC_CH2   ||
//   Returns: []ChapterDef of length CatalogChapterCount (29).                                                       // | || [B.1] DOC_CH3   ||
//   Invariants: Every ChapterDef.VolumeID references an existing VolumeDef in Volumes().                            // | || [B.1] DOC_CH4   ||
//   DAR: [E-LANG-0304 | Halt] if chapter count or volume linkage drifts.                                            // | || [B.1] DOC_CH5   ||
func Chapters() []ChapterDef {                                                                                       // | || [B.1] FN_CHS    ||
    return []ChapterDef{                                                                                             // | || [B.1] C_OPEN    ||
        {                                                                                                            // | || [B.1] C00_A     ||
            ID: "CH 00", VolumeID: "VOL 00", Slug: "Ch00_Decalogue_and_Root_Manifest",                               // | || [B.1] C00_1     ||
            Filename: "OmniCode_Ch00_Decalogue_and_Root_Manifest.pdf",                                               // | || [B.1] C00_2     ||
            Title: "Chapter 0: Foundations, Root Manifest & Decalogue Bedrock",                                      // | || [B.1] C00_3     ||
            Subtitle: "Moral Bedrock, AGENTS.md, Root Makefiles & System Configuration",                             // | || [B.1] C00_4     ||
            Prompt: "How do AGENTS.md and root manifests govern OmniCode invariants?",                               // | || [B.1] C00_5     ||
        },                                                                                                           // | || [B.1] C00_E     ||
        {                                                                                                            // | || [B.1] C01_A     ||
            ID: "CH 01", VolumeID: "VOL 00", Slug: "Ch01_Ontological_Principles_and_Boundaries",                     // | || [B.1] C01_1     ||
            Filename: "OmniCode_Ch01_Ontological_Principles_and_Boundaries.pdf",                                     // | || [B.1] C01_2     ||
            Title: "Chapter 1: Ontological Principles, Boundaries & Parts of Speech",                                // | || [B.1] C01_3     ||
            Subtitle: "Ontological Foundations, Asymmetric Boundary Algebra & Parts of Speech",                      // | || [B.1] C01_4     ||
            Prompt: "Explain BottomUp emergence [ } vs TopDown imposition { ] in OmniCode.",                         // | || [B.1] C01_5     ||
        },                                                                                                           // | || [B.1] C01_E     ||
        {                                                                                                            // | || [B.1] C02_A     ||
            ID: "CH 02", VolumeID: "VOL 01", Slug: "Ch02_Track0_Bare_Metal_Substrate_and_BIOS",                      // | || [B.1] C02_1     ||
            Filename: "OmniCode_Ch02_Track0_Bare_Metal_Substrate_and_BIOS.pdf",                                      // | || [B.1] C02_2     ||
            Title: "Chapter 2: Track 0 - Silicon Bedrock, Headers & BIOS Inception",                                 // | || [B.1] C02_3     ||
            Subtitle: "Wave-D 103/103 Headers, Floors 0..6, Stage-5 Schemas & C Probes",                             // | || [B.1] C02_4     ||
            Prompt: "Trace how Track 0 Floors 0..6 assemble bedrock.h 0xFFFF with zero heap.",                       // | || [B.1] C02_5     ||
        },                                                                                                           // | || [B.1] C02_E     ||
        {                                                                                                            // | || [B.1] C03_A     ||
            ID: "CH 03", VolumeID: "VOL 01", Slug: "Ch03_Track0_UEFI_and_Multiboot_Hypervisor",                      // | || [B.1] C03_1     ||
            Filename: "OmniCode_Ch03_Track0_UEFI_and_Multiboot_Hypervisor.pdf",                                      // | || [B.1] C03_2     ||
            Title: "Chapter 3: Track 0 - UEFI Long Mode, Multiboot & ABI Parity",                                    // | || [B.1] C03_3     ||
            Subtitle: "64-Bit UEFI PE32+, Multiboot Handshake, Rust Parity & Bare-Metal Tests",                      // | || [B.1] C03_4     ||
            Prompt: "How does Track 0 verify (+1)+(-1)=0 equilibrium across C and Rust?",                            // | || [B.1] C03_5     ||
        },                                                                                                           // | || [B.1] C03_E     ||
        {                                                                                                            // | || [B.1] C04_A     ||
            ID: "CH 04", VolumeID: "VOL 02", Slug: "Ch04_Track1_Core_and_Process_Tape_Ribbon",                       // | || [B.1] C04_1     ||
            Filename: "OmniCode_Ch04_Track1_Core_and_Process_Tape_Ribbon.pdf",                                       // | || [B.1] C04_2     ||
            Title: "Chapter 4: Track 1 - Core Types & Process Tape Ribbon",                                          // | || [B.1] C04_3     ||
            Subtitle: "TapeHead 5-Ws Ribbon, Cell, Word, Reels, Registers & Entry Points",                           // | || [B.1] C04_4     ||
            Prompt: "How does TapeHead coordinate Who, What, Where, When, Why, and How?",                            // | || [B.1] C04_5     ||
        },                                                                                                           // | || [B.1] C04_E     ||
        {                                                                                                            // | || [B.1] C05_A     ||
            ID: "CH 05", VolumeID: "VOL 02", Slug: "Ch05_Track1_Parser_and_AST",                                     // | || [B.1] C05_1     ||
            Filename: "OmniCode_Ch05_Track1_Parser_and_AST.pdf",                                                     // | || [B.1] C05_2     ||
            Title: "Chapter 5: Track 1 - Abstract Syntax Tree & Parser",                                             // | || [B.1] C05_3     ||
            Subtitle: "Lexical Tokens, Grammar Rules, AST Entities, Asides & Span Tracking",                         // | || [B.1] C05_4     ||
            Prompt: "How does the parser preserve first-class intent asides cleanly?",                               // | || [B.1] C05_5     ||
        },                                                                                                           // | || [B.1] C05_E     ||
        {                                                                                                            // | || [B.1] C06_A     ||
            ID: "CH 06", VolumeID: "VOL 02", Slug: "Ch06_Track1_AI_Cortex_and_Neural_Engine",                        // | || [B.1] C06_1     ||
            Filename: "OmniCode_Ch06_Track1_AI_Cortex_and_Neural_Engine.pdf",                                        // | || [B.1] C06_2     ||
            Title: "Chapter 6: Track 1 - AI Cortex & Neural Learning Engine",                                        // | || [B.1] C06_3     ||
            Subtitle: "Cognitive Loop, Synapses, Episodic Learner & Non-Hallucinatory Audits",                       // | || [B.1] C06_4     ||
            Prompt: "How does the AI Cortex ground deliberation in immutable truth?",                                // | || [B.1] C06_5     ||
        },                                                                                                           // | || [B.1] C06_E     ||
        {                                                                                                            // | || [B.1] C07_A     ||
            ID: "CH 07", VolumeID: "VOL 02", Slug: "Ch07_Track1_Runtime_and_Evaluator",                              // | || [B.1] C07_1     ||
            Filename: "OmniCode_Ch07_Track1_Runtime_and_Evaluator.pdf",                                              // | || [B.1] C07_2     ||
            Title: "Chapter 7: Track 1 - Runtime Environment & Evaluator",                                           // | || [B.1] C07_3     ||
            Subtitle: "SVO Verbs, Causal Clock, Monotonic Time, Transactions & Rollback",                            // | || [B.1] C07_4     ||
            Prompt: "How does causal time advance strictly forward during rollback?",                                // | || [B.1] C07_5     ||
        },                                                                                                           // | || [B.1] C07_E     ||
        {                                                                                                            // | || [B.1] C08_A     ||
            ID: "CH 08", VolumeID: "VOL 02", Slug: "Ch08_Track1_Bytecode_Assembler",                                 // | || [B.1] C08_1     ||
            Filename: "OmniCode_Ch08_Track1_Bytecode_Assembler.pdf",                                                 // | || [B.1] C08_2     ||
            Title: "Chapter 8: Track 1 - Bytecode Assembler & Lowering",                                             // | || [B.1] C08_3     ||
            Subtitle: "Instruction Encodings, Lowering Lexicon Tapes to Machine Words",                              // | || [B.1] C08_4     ||
            Prompt: "Trace lowering from process tape rolls to 64-bit machine words.",                               // | || [B.1] C08_5     ||
        },                                                                                                           // | || [B.1] C08_E     ||
        {                                                                                                            // | || [B.1] C09_A     ||
            ID: "CH 09", VolumeID: "VOL 02", Slug: "Ch09_Track1_Diagnostics_Linter",                                 // | || [B.1] C09_1     ||
            Filename: "OmniCode_Ch09_Track1_Diagnostics_Linter.pdf",                                                 // | || [B.1] C09_2     ||
            Title: "Chapter 9: Track 1 - Diagnostics & Linter Subsystem",                                            // | || [B.1] C09_3     ||
            Subtitle: "Preflight Boundary Audits, Block Slicing, SVO Syntax & QuadState",                            // | || [B.1] C09_4     ||
            Prompt: "Why is structured linter telemetry essential for DAR self-healing?",                            // | || [B.1] C09_5     ||
        },                                                                                                           // | || [B.1] C09_E     ||
        {                                                                                                            // | || [B.1] C10_A     ||
            ID: "CH 10", VolumeID: "VOL 02", Slug: "Ch10_Track1_Diagnostics_Logger_and_Query",                       // | || [B.1] C10_1     ||
            Filename: "OmniCode_Ch10_Track1_Diagnostics_Logger_and_Query.pdf",                                       // | || [B.1] C10_2     ||
            Title: "Chapter 10: Track 1 - Diagnostics Logger & Query Engine",                                        // | || [B.1] C10_3     ||
            Subtitle: "Universal Bus, Dual-Rail Failpoints, Flight Recorder & Query Engine",                         // | || [B.1] C10_4     ||
            Prompt: "How does the query engine index episodic memory notes for diagnostics?",                        // | || [B.1] C10_5     ||
        },                                                                                                           // | || [B.1] C10_E     ||
        {                                                                                                            // | || [B.1] C11_A     ||
            ID: "CH 11", VolumeID: "VOL 02", Slug: "Ch11_Track1_Restorator_and_Debugger",                            // | || [B.1] C11_1     ||
            Filename: "OmniCode_Ch11_Track1_Restorator_and_Debugger.pdf",                                            // | || [B.1] C11_2     ||
            Title: "Chapter 11: Track 1 - Restorator & Debugger Self-Healing",                                       // | || [B.1] C11_3     ||
            Subtitle: "DAR Closed Loop, Test Oracles, Patch Synthesis & Recovery Gates",                             // | || [B.1] C11_4     ||
            Prompt: "How does the Restorator remediate structural defects safely?",                                  // | || [B.1] C11_5     ||
        },                                                                                                           // | || [B.1] C11_E     ||
        {                                                                                                            // | || [B.1] C12_A     ||
            ID: "CH 12", VolumeID: "VOL 02", Slug: "Ch12_Track1_Terminal_Studio_and_Hover",                          // | || [B.1] C12_1     ||
            Filename: "OmniCode_Ch12_Track1_Terminal_Studio_and_Hover.pdf",                                          // | || [B.1] C12_2     ||
            Title: "Chapter 12: Track 1 - Terminal, REPL & Hover Inspection",                                        // | || [B.1] C12_3     ||
            Subtitle: "Interactive REPL, Task Scheduler, OmniStudio HUD & Hover Cards",                              // | || [B.1] C12_4     ||
            Prompt: "How does hover inspection map tape rolls back to .omni sources?",                               // | || [B.1] C12_5     ||
        },                                                                                                           // | || [B.1] C12_E     ||
        {                                                                                                            // | || [B.1] C13_A     ||
            ID: "CH 13", VolumeID: "VOL 02", Slug: "Ch13_Track1_Verification_and_Tripwires",                         // | || [B.1] C13_1     ||
            Filename: "OmniCode_Ch13_Track1_Verification_and_Tripwires.pdf",                                         // | || [B.1] C13_2     ||
            Title: "Chapter 13: Track 1 - Verification & Functional Test Suites",                                    // | || [B.1] C13_3     ||
            Subtitle: "Tripwires, Boot Verification, Assemble Invariants & Self-Audit",                              // | || [B.1] C13_4     ||
            Prompt: "How do tripwire tests prove zero-disk-mutation on dry runs?",                                   // | || [B.1] C13_5     ||
        },                                                                                                           // | || [B.1] C13_E     ||
        {                                                                                                            // | || [B.1] C14_A     ||
            ID: "CH 14", VolumeID: "VOL 03", Slug: "Ch14_Track2_Lexicon_Character_Primitive",                        // | || [B.1] C14_1     ||
            Filename: "OmniCode_Ch14_Track2_Lexicon_Character_Primitive.pdf",                                        // | || [B.1] C14_2     ||
            Title: "Chapter 14: Track 2 - Lexicon: Character Primitive Type",                                        // | || [B.1] C14_3     ||
            Subtitle: "Single-Cell Enclosure, Bit Rails & 5-Trit / 8-Bit ASCII Bijection",                           // | || [B.1] C14_4     ||
            Prompt: "Explain the 5-trit / 8-bit ASCII bijection for character primitives.",                          // | || [B.1] C14_5     ||
        },                                                                                                           // | || [B.1] C14_E     ||
        {                                                                                                            // | || [B.1] C15_A     ||
            ID: "CH 15", VolumeID: "VOL 03", Slug: "Ch15_Track2_Lexicon_Number_Primitive",                           // | || [B.1] C15_1     ||
            Filename: "OmniCode_Ch15_Track2_Lexicon_Number_Primitive.pdf",                                           // | || [B.1] C15_2     ||
            Title: "Chapter 15: Track 2 - Lexicon: Number Primitive Type",                                           // | || [B.1] C15_3     ||
            Subtitle: "Dual-Rail Polar Planes, 32-Trit Word & Zero-Sum Balanced ALU",                                // | || [B.1] C15_4     ||
            Prompt: "How does dual-rail balanced ternary enable O(1) rail-swap negation?",                           // | || [B.1] C15_5     ||
        },                                                                                                           // | || [B.1] C15_E     ||
        {                                                                                                            // | || [B.1] C16_A     ||
            ID: "CH 16", VolumeID: "VOL 03", Slug: "Ch16_Track2_Lexicon_State_and_Containers",                       // | || [B.1] C16_1     ||
            Filename: "OmniCode_Ch16_Track2_Lexicon_State_and_Containers.pdf",                                       // | || [B.1] C16_2     ||
            Title: "Chapter 16: Track 2 - Lexicon: State, Containers & Primitive Types",                             // | || [B.1] C16_3     ||
            Subtitle: "Quad-State T4 Clock, Memory Envelopes, Bounded Sites & Records",                              // | || [B.1] C16_4     ||
            Prompt: "How do IT, BOUND, and TURN govern canonical loop cadence?",                                     // | || [B.1] C16_5     ||
        },                                                                                                           // | || [B.1] C16_E     ||
        {                                                                                                            // | || [B.1] C17_A     ||
            ID: "CH 17", VolumeID: "VOL 03", Slug: "Ch17_Track2_Lexicon_Nouns_and_Vessels",                          // | || [B.1] C17_1     ||
            Filename: "OmniCode_Ch17_Track2_Lexicon_Nouns_and_Vessels.pdf",                                          // | || [B.1] C17_2     ||
            Title: "Chapter 17: Track 2 - Lexicon: Systems, Places & Covenant Vessels",                              // | || [B.1] C17_3     ||
            Subtitle: "Operators, Supervisors, Storehouses, Partitions & Stewards",                                  // | || [B.1] C17_4     ||
            Prompt: "Trace how Covenant Storehouses partition memory vaults safely.",                                // | || [B.1] C17_5     ||
        },                                                                                                           // | || [B.1] C17_E     ||
        {                                                                                                            // | || [B.1] C18_A     ||
            ID: "CH 18", VolumeID: "VOL 03", Slug: "Ch18_Track2_Lexicon_Verbs_and_Operators",                        // | || [B.1] C18_1     ||
            Filename: "OmniCode_Ch18_Track2_Lexicon_Verbs_and_Operators.pdf",                                        // | || [B.1] C18_2     ||
            Title: "Chapter 18: Track 2 - Lexicon: Verbs, Pronouns & Directional Operators",                         // | || [B.1] C18_3     ||
            Subtitle: "Directional SVO Verbs, Scale Vectors, Ascension & Descension",                                // | || [B.1] C18_4     ||
            Prompt: "Contrast ascension (/-^) and descension (\\-v) across scales.",                                 // | || [B.1] C18_5     ||
        },                                                                                                           // | || [B.1] C18_E     ||
        {                                                                                                            // | || [B.1] C19_A     ||
            ID: "CH 19", VolumeID: "VOL 03", Slug: "Ch19_Track2_Lexicon_Modifiers_and_Connectives",                  // | || [B.1] C19_1     ||
            Filename: "OmniCode_Ch19_Track2_Lexicon_Modifiers_and_Connectives.pdf",                                  // | || [B.1] C19_2     ||
            Title: "Chapter 19: Track 2 - Modifiers, Conjunctions & Guard Traps",                                    // | || [B.1] C19_3     ||
            Subtitle: "Invariants, Quad-States, Cadence, Pipelines & Adversative Caveats",                           // | || [B.1] C19_4     ||
            Prompt: "How does the adversative caveat (!) guard semantic boundaries?",                                // | || [B.1] C19_5     ||
        },                                                                                                           // | || [B.1] C19_E     ||
        {                                                                                                            // | || [B.1] C20_A     ||
            ID: "CH 20", VolumeID: "VOL 03", Slug: "Ch20_Track2_Standard_Library_Modules",                           // | || [B.1] C20_1     ||
            Filename: "OmniCode_Ch20_Track2_Standard_Library_Modules.pdf",                                           // | || [B.1] C20_2     ||
            Title: "Chapter 20: Track 2 - Standard Library Modules",                                                 // | || [B.1] C20_3     ||
            Subtitle: "Core Logic, Vector Mathematics, Arithmetic & Memory Management",                              // | || [B.1] C20_4     ||
            Prompt: "How do stdlib modules export pure invariants without side effects?",                            // | || [B.1] C20_5     ||
        },                                                                                                           // | || [B.1] C20_E     ||
        {                                                                                                            // | || [B.1] C21_A     ||
            ID: "CH 21", VolumeID: "VOL 04", Slug: "Ch21_Track3_Storage_Scripture_and_Studio",                       // | || [B.1] C21_1     ||
            Filename: "OmniCode_Ch21_Track3_Storage_Scripture_and_Studio.pdf",                                       // | || [B.1] C21_2     ||
            Title: "Chapter 21: Track 3 - Storage, Scripture Bedrock & Studio Bridges",                              // | || [B.1] C21_3     ||
            Subtitle: "VaultFS, Public-Domain KJV/WEB Roots, C99/Lua Bridges & Studio HUD",                          // | || [B.1] C21_4     ||
            Prompt: "How does Track 3 ground public-domain Scripture and VaultFS safely?",                           // | || [B.1] C21_5     ||
        },                                                                                                           // | || [B.1] C21_E     ||
        {                                                                                                            // | || [B.1] C22_A     ||
            ID: "CH 22", VolumeID: "VOL 05", Slug: "Ch22_Track4_FaithNet_and_Episodic_Scrolls",                      // | || [B.1] C22_1     ||
            Filename: "OmniCode_Ch22_Track4_FaithNet_and_Episodic_Scrolls.pdf",                                      // | || [B.1] C22_2     ||
            Title: "Chapter 22: Track 4 - FaithNet Networking & Episodic Scrolls",                                   // | || [B.1] C22_3     ||
            Subtitle: "FNP/1 512B Floppy Sector Protocol, Airlock LAN & Persistent State",                           // | || [B.1] C22_4     ||
            Prompt: "How does FaithNet maintain offline-first sovereign networking?",                                // | || [B.1] C22_5     ||
        },                                                                                                           // | || [B.1] C22_E     ||
        {                                                                                                            // | || [B.1] C23_A     ||
            ID: "CH 23", VolumeID: "VOL 06", Slug: "Ch23_Track5_Architecture_and_Logic",                             // | || [B.1] C23_1     ||
            Filename: "OmniCode_Ch23_Track5_Architecture_and_Logic.pdf",                                             // | || [B.1] C23_2     ||
            Title: "Chapter 23: Track 5 - Systems Architecture & Balanced Logic",                                    // | || [B.1] C23_3     ||
            Subtitle: "Coordinate Computation, Execution Pipelines & 5-Block Architecture",                          // | || [B.1] C23_4     ||
            Prompt: "Explain the synergy between 5-block framing and balanced ternary math.",                        // | || [B.1] C23_5     ||
        },                                                                                                           // | || [B.1] C23_E     ||
        {                                                                                                            // | || [B.1] C24_A     ||
            ID: "CH 24", VolumeID: "VOL 06", Slug: "Ch24_Track5_Cognitive_Systems_and_Infra",                        // | || [B.1] C24_1     ||
            Filename: "OmniCode_Ch24_Track5_Cognitive_Systems_and_Infra.pdf",                                        // | || [B.1] C24_2     ||
            Title: "Chapter 24: Track 5 - Cognitive Systems, Engine & Archives",                                     // | || [B.1] C24_3     ||
            Subtitle: "Cornerstone Tenebris-and-Lux Engine, Archives & Legacy Scripts",                              // | || [B.1] C24_4     ||
            Prompt: "How do Cornerstone Track 6 and historical archives inform clean rooms?",                        // | || [B.1] C24_5     ||
        },                                                                                                           // | || [B.1] C24_E     ||
        {                                                                                                            // | || [B.1] C25_A     ||
            ID: "CH 25", VolumeID: "VOL 00", Slug: "Ch25_CleanRoom_Library_and_Cognitive_BIOS",                      // | || [B.1] C25_1     ||
            Filename: "OmniCode_Ch25_CleanRoom_Library_and_Cognitive_BIOS.pdf",                                      // | || [B.1] C25_2     ||
            Title: "Chapter 25: Clean-Room 5-Volume Library & Portable Cognitive BIOS",                              // | || [B.1] C25_3     ||
            Subtitle: "omnicode/docs/volume_01..05, .agents/ Skills, Living Games & cpi-si",                         // | || [B.1] C25_4     ||
            Prompt: "How do omnicode/docs and omnicode/.agents preserve CPI-SI continuity?",                         // | || [B.1] C25_5     ||
        },                                                                                                           // | || [B.1] C25_E     ||
        {                                                                                                            // | || [B.1] C26_A     ||
            ID: "CH 26", VolumeID: "VOL 07", Slug: "Ch26_Track7_Validator_Templates_and_Schemas",                    // | || [B.1] C26_1     ||
            Filename: "OmniCode_Ch26_Track7_Validator_Templates_and_Schemas.pdf",                                    // | || [B.1] C26_2     ||
            Title: "Chapter 26: Track 7 - omnicheck Validator, Templates & Living Schemas",                          // | || [B.1] C26_3     ||
            Subtitle: "Minimal-Root Rust 2024 omnicheck, 23 Auditors, 131 Schemas & ALGO-02",                        // | || [B.1] C26_4     ||
            Prompt: "How does omnicheck enforce 5-Block framing across 16 language families?",                       // | || [B.1] C26_5     ||
        },                                                                                                           // | || [B.1] C26_E     ||
        {                                                                                                            // | || [B.1] C27_A     ||
            ID: "CH 27", VolumeID: "VOL 07", Slug: "Ch27_Track7_Infra_CMake_and_Bridge_Ops",                         // | || [B.1] C27_1     ||
            Filename: "OmniCode_Ch27_Track7_Infra_CMake_and_Bridge_Ops.pdf",                                         // | || [B.1] C27_2     ||
            Title: "Chapter 27: Track 7 - CMake House, infra/omni, Links & Drive Bridge",                            // | || [B.1] C27_3     ||
            Subtitle: "10-Floor CMake House, Go Conductor, Airlock Pickup & Cloud Setup",                            // | || [B.1] C27_4     ||
            Prompt: "How do the 10-Floor CMake House and infra/omni orchestrate Tracks 0..7?",                       // | || [B.1] C27_5     ||
        },                                                                                                           // | || [B.1] C27_E     ||
        {                                                                                                            // | || [B.1] C28_A     ||
            ID: "CH 28", VolumeID: "VOL 07", Slug: "Ch28_Track7_Publishing_and_OpenSourceEra",                       // | || [B.1] C28_1     ||
            Filename: "OmniCode_Ch28_Track7_Publishing_and_OpenSourceEra.pdf",                                       // | || [B.1] C28_2     ||
            Title: "Chapter 28: Track 7 - PDF Publishing Pipeline & Open-Source-Era",                                // | || [B.1] C28_3     ||
            Subtitle: "Zero-Dep Go PDF Publisher, Offline-Season 3-MCP Suite & Local Models",                        // | || [B.1] C28_4     ||
            Prompt: "How do pdf_pipeline and .[open-source-era] keep publishing sovereign?",                         // | || [B.1] C28_5     ||
        },                                                                                                           // | || [B.1] C28_E     ||
    }                                                                                                                // | || [B.1] C_CLOSE   ||
}                                                                                                                    // | || [B.1] FN_CHSE   ||
// VolumeByID looks up one VolumeDef by exact ID (e.g. "VOL 07") cleanly.                                            // | || [B.1] DOC_VID1  ||
//   Parameters: id - exact volume key string.                                                                       // | || [B.1] DOC_VID2  ||
//   Returns: (VolumeDef, true) when matched, else (zero, false).                                                    // | || [B.1] DOC_VID3  ||
//   Invariants: Pure linear scan over 8 immutable entries; zero mutation.                                           // | || [B.1] DOC_VID4  ||
//   DAR: [W-LANG-0303] caller falls back to VOL 00 when unmatched.                                                  // | || [B.1] DOC_VID5  ||
func VolumeByID(id string) (VolumeDef, bool) {                                                                       // | || [B.1] FN_VID    ||
    for _, v := range Volumes() {                                                                                    // | || [B.1] VID_LP    ||
        if v.ID == id {                                                                                              // | || [B.1] VID_EQ    ||
            return v, true                                                                                           // | || [B.1] VID_HIT   ||
        }                                                                                                            // | || [B.1] VID_FI    ||
    }                                                                                                                // | || [B.1] VID_END   ||
    return VolumeDef{}, false                                                                                        // | || [B.1] VID_MISS  ||
}                                                                                                                    // | || [B.1] FN_VIDE   ||
// ChapterByID looks up one ChapterDef by exact ID (e.g. "CH 26") cleanly.                                           // | || [B.1] DOC_CID1  ||
//   Parameters: id - exact chapter key string.                                                                      // | || [B.1] DOC_CID2  ||
//   Returns: (ChapterDef, true) when matched, else (zero, false).                                                   // | || [B.1] DOC_CID3  ||
//   Invariants: Pure linear scan over 29 immutable entries; zero mutation.                                          // | || [B.1] DOC_CID4  ||
//   DAR: [W-LANG-0303] unmatched IDs return false cleanly without panic.                                            // | || [B.1] DOC_CID5  ||
func ChapterByID(id string) (ChapterDef, bool) {                                                                     // | || [B.1] FN_CID    ||
    for _, c := range Chapters() {                                                                                   // | || [B.1] CID_LP    ||
        if c.ID == id {                                                                                              // | || [B.1] CID_EQ    ||
            return c, true                                                                                           // | || [B.1] CID_HIT   ||
        }                                                                                                            // | || [B.1] CID_FI    ||
    }                                                                                                                // | || [B.1] CID_END   ||
    return ChapterDef{}, false                                                                                       // | || [B.1] CID_MISS  ||
}                                                                                                                    // | || [B.1] FN_CIDE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Secret Quarantine, Binary Sniffing & Path Classifier | Z=0 QUARANTINE ]---------------------+ || [B.2] QUARANT   ||
// || | DOC: WHAT - Quarantines secrets/build outputs, sniffs binary files, and routes clean-room + legacy paths.       | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures `.env*`, `cipher.rs`, `_INCOMING/`, `_PHONE_REVIEW/` & SQLite DBs never enter a manual.     | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - `IsQuarantinedPath`, `IsBinaryFile` (extension + 1024B NUL sniff) & `ClassifyPath` (`CH 00..28`).   | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Quarantine Firewall, Binary Sniffer & Taxonomy Router ([MIN/REQ]) ]-------------------------------  | || [B.2.1] Q_FN    ||
// || | - - [ Group B.2.1.a: Fail-Closed Quarantine & Path Routing ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
// IsQuarantinedPath returns true when relPath must never enter generated manuals or manifests.                      // | || [B.2] DOC_QP1   ||
//   Parameters: relPath - repository-relative path (forward or platform slashes).                                   // | || [B.2] DOC_QP2   ||
//   Returns: true for secrets (.env*, cipher.rs, _INCOMING, _PHONE_REVIEW), build dirs & shards.                    // | || [B.2] DOC_QP3   ||
//   Invariants: Pure string/path check; fails closed on any secret segment or forbidden suffix.                     // | || [B.2] DOC_QP4   ||
//   DAR: [E-LANG-0304 | Halt] guarantees sovereign secret quarantine across all publish runs.                       // | || [B.2] DOC_QP5   ||
func IsQuarantinedPath(relPath string) bool {                                                                        // | || [B.2] FN_QP     ||
    norm := filepath.ToSlash(filepath.Clean(relPath))                                                                // | || [B.2] QP_NORM   ||
    lower := strings.ToLower(norm)                                                                                   // | || [B.2] QP_LOW    ||
    if strings.Contains(lower, "bedrock/scripture/kjv/") ||                                                          // | || [B.2] QP_KJV    ||
        strings.Contains(lower, "bedrock/scripture/web/") ||                                                         // | || [B.2] QP_WEB    ||
        strings.Contains(lower, "bedrock/scripture/indexes/") ||                                                     // | || [B.2] QP_IDX    ||
        strings.Contains(lower, "bedrock/scripture/duo-bible/") {                                                    // | || [B.2] QP_DUO    ||
        return true                                                                                                  // | || [B.2] QP_SHRD   ||
    }                                                                                                                // | || [B.2] QP_SE     ||
    parts := strings.Split(norm, "/")                                                                                // | || [B.2] QP_SPLT   ||
    for i, part := range parts {                                                                                     // | || [B.2] QP_LP     ||
        lp := strings.ToLower(part)                                                                                  // | || [B.2] QP_LP1    ||
        switch lp {                                                                                                  // | || [B.2] QP_SW     ||
        case ".git", "target", ".vscode", ".gemini", "node_modules", "__pycache__",                                  // | || [B.2] QP_C1     ||
            ".cargo", "dist", "notebooklm", "scrolls", "_incoming", "_phone_review",                                 // | || [B.2] QP_C2     ||
            ".aliases", ".links", "![.agents]":                                                                      // | || [B.2] QP_C3     ||
            return true                                                                                              // | || [B.2] QP_T1     ||
        }                                                                                                            // | || [B.2] QP_SWE    ||
        if strings.HasPrefix(lp, ".env") || lp == "cipher.rs" {                                                      // | || [B.2] QP_SEC    ||
            return true                                                                                              // | || [B.2] QP_T2     ||
        }                                                                                                            // | || [B.2] QP_SE2    ||
        isLast := i == len(parts)-1                                                                                  // | || [B.2] QP_LAST   ||
        if isLast {                                                                                                  // | || [B.2] QP_LI     ||
            if strings.HasSuffix(lp, "~") || strings.HasSuffix(lp, ".tmp") ||                                        // | || [B.2] QP_SUF1   ||
                strings.HasSuffix(lp, ".tmp.html") || strings.HasSuffix(lp, ".db") ||                                // | || [B.2] QP_SUF2   ||
                strings.HasSuffix(lp, ".db-wal") || strings.HasSuffix(lp, ".db-shm") ||                              // | || [B.2] QP_SUF3   ||
                strings.HasSuffix(lp, ".sqlite") {                                                                   // | || [B.2] QP_SUF4   ||
                return true                                                                                          // | || [B.2] QP_T3     ||
            }                                                                                                        // | || [B.2] QP_SUFE   ||
        }                                                                                                            // | || [B.2] QP_LE     ||
    }                                                                                                                // | || [B.2] QP_LPE    ||
    return false                                                                                                     // | || [B.2] QP_OK     ||
}                                                                                                                    // | || [B.2] FN_QPE    ||
// IsBinaryFile checks extension denylist and NUL bytes inside the first 1024 bytes of fullPath.                     // | || [B.2] DOC_BIN1  ||
//   Parameters: fullPath - absolute filesystem path to inspect.                                                     // | || [B.2] DOC_BIN2  ||
//   Returns: true for binary extensions, unreadable files, or NUL-containing headers.                               // | || [B.2] DOC_BIN3  ||
//   Invariants: Closes file descriptor immediately via defer; reads at most 1024 bytes.                             // | || [B.2] DOC_BIN4  ||
//   DAR: [W-LANG-0303] falls back to binary placeholder cleanly on unreadable files.                                // | || [B.2] DOC_BIN5  ||
func IsBinaryFile(fullPath string) bool {                                                                            // | || [B.2] FN_BIN    ||
    ext := strings.ToLower(filepath.Ext(fullPath))                                                                   // | || [B.2] BIN_EXT   ||
    switch ext {                                                                                                     // | || [B.2] BIN_SW    ||
    case ".pdf", ".img", ".elf", ".efi", ".bin", ".iso", ".png", ".jpg", ".jpeg",                                    // | || [B.2] BIN_C1    ||
        ".gif", ".ico", ".woff", ".woff2", ".ttf", ".eot", ".tar", ".gz", ".zip",                                    // | || [B.2] BIN_C2    ||
        ".pyc", ".o", ".a", ".so", ".dylib", ".rlib", ".m4a", ".mp3", ".mp4", ".db":                                 // | || [B.2] BIN_C3    ||
        return true                                                                                                  // | || [B.2] BIN_T1    ||
    }                                                                                                                // | || [B.2] BIN_SWE   ||
    f, err := os.Open(fullPath)                                                                                      // | || [B.2] BIN_OPN   ||
    if err != nil {                                                                                                  // | || [B.2] BIN_ERR   ||
        return true                                                                                                  // | || [B.2] BIN_T2    ||
    }                                                                                                                // | || [B.2] BIN_ERE   ||
    defer f.Close()                                                                                                  // | || [B.2] BIN_CLS   ||
    buf := make([]byte, CatalogBinarySniffBytes)                                                                     // | || [B.2] BIN_BUF   ||
    n, _ := f.Read(buf)                                                                                              // | || [B.2] BIN_RD    ||
    return bytes.IndexByte(buf[:n], 0) >= 0                                                                          // | || [B.2] BIN_NUL   ||
}                                                                                                                    // | || [B.2] FN_BINE   ||
// ClassifyPath maps any clean-room or legacy repository-relative path onto a canonical ChapterID.                   // | || [B.2] DOC_CP1   ||
//   Parameters: relPath - repository-relative file path.                                                            // | || [B.2] DOC_CP2   ||
//   Returns: canonical ChapterDef.ID ("CH 00".."CH 28").                                                            // | || [B.2] DOC_CP3   ||
//   Invariants: Pure deterministic classifier; every valid path resolves to an active ChapterDef.                   // | || [B.2] DOC_CP4   ||
//   DAR: [W-LANG-0303] unmatched paths fall back cleanly to "CH 00".                                                // | || [B.2] DOC_CP5   ||
func ClassifyPath(relPath string) string {                                                                           // | || [B.2] FN_CP     ||
    norm := filepath.ToSlash(filepath.Clean(relPath))                                                                // | || [B.2] CP_NORM   ||
    p := strings.ToLower(norm)                                                                                       // | || [B.2] CP_LOW    ||
    if !strings.Contains(norm, "/") {                                                                                // | || [B.2] CP_ROOT   ||
        return "CH 00"                                                                                               // | || [B.2] CP_R0     ||
    }                                                                                                                // | || [B.2] CP_RE     ||
    if strings.Contains(p, "omnicode/docs/") || strings.Contains(p, "omnicode/.agents/") {                           // | || [B.2] CP_LIB    ||
        return "CH 25"                                                                                               // | || [B.2] CP_R25    ||
    }                                                                                                                // | || [B.2] CP_LE     ||
    if strings.Contains(p, ".[open-source-era]/") {                                                                  // | || [B.2] CP_ERA    ||
        return "CH 28"                                                                                               // | || [B.2] CP_R28A   ||
    }                                                                                                                // | || [B.2] CP_EE     ||
    if strings.Contains(p, "omnicode/cmake/") {                                                                      // | || [B.2] CP_CMK    ||
        return "CH 27"                                                                                               // | || [B.2] CP_R27A   ||
    }                                                                                                                // | || [B.2] CP_CE     ||
    if strings.Contains(p, "track 7") {                                                                              // | || [B.2] CP_T7     ||
        if strings.Contains(p, "/publishing/") {                                                                     // | || [B.2] CP_T7P    ||
            return "CH 28"                                                                                           // | || [B.2] CP_R28B   ||
        }                                                                                                            // | || [B.2] CP_T7PE   ||
        if strings.Contains(p, "/infra/") || strings.HasSuffix(p, "cmakelists.txt") ||                               // | || [B.2] CP_T7I    ||
            strings.HasSuffix(p, "cmake.slate") {                                                                    // | || [B.2] CP_T7I2   ||
            return "CH 27"                                                                                           // | || [B.2] CP_R27B   ||
        }                                                                                                            // | || [B.2] CP_T7IE   ||
        return "CH 26"                                                                                               // | || [B.2] CP_R26    ||
    }                                                                                                                // | || [B.2] CP_T7E    ||
    if strings.Contains(p, "track 5") && strings.Contains(p, "01_foundations") {                                     // | || [B.2] CP_FND    ||
        return "CH 01"                                                                                               // | || [B.2] CP_R01    ||
    }                                                                                                                // | || [B.2] CP_FE     ||
    if strings.Contains(p, "track 0") {                                                                              // | || [B.2] CP_T0     ||
        if strings.Contains(p, "uefi") || strings.Contains(p, "multiboot") ||                                        // | || [B.2] CP_T0U    ||
            strings.Contains(p, "bootx64") || strings.Contains(p, "/tests/") {                                       // | || [B.2] CP_T0U2   ||
            return "CH 03"                                                                                           // | || [B.2] CP_R03    ||
        }                                                                                                            // | || [B.2] CP_T0UE   ||
        return "CH 02"                                                                                               // | || [B.2] CP_R02    ||
    }                                                                                                                // | || [B.2] CP_T0E    ||
    if strings.Contains(p, "track 1") {                                                                              // | || [B.2] CP_T1     ||
        return classifyTrack1Path(p)                                                                                 // | || [B.2] CP_T1C    ||
    }                                                                                                                // | || [B.2] CP_T1E    ||
    if strings.Contains(p, "track 2") {                                                                              // | || [B.2] CP_T2     ||
        return classifyTrack2Path(p)                                                                                 // | || [B.2] CP_T2C    ||
    }                                                                                                                // | || [B.2] CP_T2E    ||
    if strings.Contains(p, "track 3") {                                                                              // | || [B.2] CP_T3     ||
        return "CH 21"                                                                                               // | || [B.2] CP_R21    ||
    }                                                                                                                // | || [B.2] CP_T3E    ||
    if strings.Contains(p, "track 4") || strings.HasPrefix(p, "faithnet/") {                                         // | || [B.2] CP_T4     ||
        return "CH 22"                                                                                               // | || [B.2] CP_R22    ||
    }                                                                                                                // | || [B.2] CP_T4E    ||
    if strings.Contains(p, "track 5") || strings.HasPrefix(p, "tenebris-and-lux/") ||                                // | || [B.2] CP_T5     ||
        strings.HasPrefix(p, "scripts/") {                                                                           // | || [B.2] CP_T5B    ||
        if strings.Contains(p, "02_logic_and_algebra") || strings.Contains(p, "03_architecture") {                   // | || [B.2] CP_T5A    ||
            return "CH 23"                                                                                           // | || [B.2] CP_R23    ||
        }                                                                                                            // | || [B.2] CP_T5AE   ||
        return "CH 24"                                                                                               // | || [B.2] CP_R24    ||
    }                                                                                                                // | || [B.2] CP_T5E    ||
    return "CH 00"                                                                                                   // | || [B.2] CP_DEF    ||
}                                                                                                                    // | || [B.2] FN_CPE    ||
// classifyTrack1Path sub-routes Track 1 Host Engine files into CH 04..CH 13 cleanly.                                // | || [B.2] DOC_T1A   ||
//   Parameters: p - lowercase forward-slash relative path inside Track 1.                                           // | || [B.2] DOC_T1B   ||
//   Returns: canonical ChapterID in {"CH 04".."CH 13"}.                                                             // | || [B.2] DOC_T1C   ||
//   Invariants: Pure string router preserving legacy Track 1 chapter splits.                                        // | || [B.2] DOC_T1D   ||
//   DAR: Defaults unmatched Track 1 core files cleanly to "CH 04".                                                  // | || [B.2] DOC_T1E   ||
func classifyTrack1Path(p string) string {                                                                           // | || [B.2] FN_T1     ||
    if strings.Contains(p, "/tests/") {                                                                              // | || [B.2] T1_TST    ||
        return "CH 13"                                                                                               // | || [B.2] T1_R13    ||
    }                                                                                                                // | || [B.2] T1_TE     ||
    if strings.Contains(p, "/src/parser/") || strings.Contains(p, "/src/ast/") {                                     // | || [B.2] T1_AST    ||
        return "CH 05"                                                                                               // | || [B.2] T1_R05    ||
    }                                                                                                                // | || [B.2] T1_AE     ||
    if strings.Contains(p, "/src/ai/") {                                                                             // | || [B.2] T1_AI     ||
        return "CH 06"                                                                                               // | || [B.2] T1_R06    ||
    }                                                                                                                // | || [B.2] T1_AIE    ||
    if strings.Contains(p, "/src/runtime/environment/") ||                                                           // | || [B.2] T1_RT     ||
        strings.Contains(p, "/src/runtime/evaluator/") {                                                             // | || [B.2] T1_RT2    ||
        return "CH 07"                                                                                               // | || [B.2] T1_R07    ||
    }                                                                                                                // | || [B.2] T1_RTE    ||
    if strings.Contains(p, "/src/runtime/assembler/") {                                                              // | || [B.2] T1_ASM    ||
        return "CH 08"                                                                                               // | || [B.2] T1_R08    ||
    }                                                                                                                // | || [B.2] T1_ASME   ||
    if strings.Contains(p, "/src/diagnostics/linter/") {                                                             // | || [B.2] T1_LNT    ||
        return "CH 09"                                                                                               // | || [B.2] T1_R09    ||
    }                                                                                                                // | || [B.2] T1_LNTE   ||
    if strings.Contains(p, "/src/diagnostics/logger/") {                                                             // | || [B.2] T1_LOG    ||
        return "CH 10"                                                                                               // | || [B.2] T1_R10    ||
    }                                                                                                                // | || [B.2] T1_LOGE   ||
    if strings.Contains(p, "/src/diagnostics/debugger/") ||                                                          // | || [B.2] T1_DBG    ||
        strings.Contains(p, "/src/diagnostics/restorator/") || strings.Contains(p, "dar_detect") {                   // | || [B.2] T1_DBG2   ||
        return "CH 11"                                                                                               // | || [B.2] T1_R11    ||
    }                                                                                                                // | || [B.2] T1_DBGE   ||
    if strings.Contains(p, "/src/terminal/") || strings.Contains(p, "/src/cli/") ||                                  // | || [B.2] T1_TRM    ||
        strings.Contains(p, "hover") {                                                                               // | || [B.2] T1_TRM2   ||
        return "CH 12"                                                                                               // | || [B.2] T1_R12    ||
    }                                                                                                                // | || [B.2] T1_TRME   ||
    return "CH 04"                                                                                                   // | || [B.2] T1_DEF    ||
}                                                                                                                    // | || [B.2] FN_T1E    ||
// classifyTrack2Path sub-routes Track 2 Language & StdLib files into CH 14..CH 20 cleanly.                          // | || [B.2] DOC_T2A   ||
//   Parameters: p - lowercase forward-slash relative path inside Track 2.                                           // | || [B.2] DOC_T2B   ||
//   Returns: canonical ChapterID in {"CH 14".."CH 20"}.                                                             // | || [B.2] DOC_T2C   ||
//   Invariants: Pure string router preserving legacy Track 2 lexicon splits.                                        // | || [B.2] DOC_T2D   ||
//   DAR: Defaults unmatched Track 2 files cleanly to "CH 16".                                                       // | || [B.2] DOC_T2E   ||
func classifyTrack2Path(p string) string {                                                                           // | || [B.2] FN_T2     ||
    if strings.Contains(p, "01_nouns/ideas/types/character") {                                                       // | || [B.2] T2_CHR    ||
        return "CH 14"                                                                                               // | || [B.2] T2_R14    ||
    }                                                                                                                // | || [B.2] T2_CE     ||
    if strings.Contains(p, "01_nouns/ideas/types/number") {                                                          // | || [B.2] T2_NUM    ||
        return "CH 15"                                                                                               // | || [B.2] T2_R15    ||
    }                                                                                                                // | || [B.2] T2_NE     ||
    if strings.Contains(p, "01_nouns/ideas/types") {                                                                 // | || [B.2] T2_TYP    ||
        return "CH 16"                                                                                               // | || [B.2] T2_R16    ||
    }                                                                                                                // | || [B.2] T2_TE     ||
    if strings.Contains(p, "01_nouns") {                                                                             // | || [B.2] T2_NN     ||
        return "CH 17"                                                                                               // | || [B.2] T2_R17    ||
    }                                                                                                                // | || [B.2] T2_NNE    ||
    if strings.Contains(p, "02_pronouns") || strings.Contains(p, "03_verbs") ||                                      // | || [B.2] T2_VRB    ||
        strings.Contains(p, "/operators/") {                                                                         // | || [B.2] T2_VRB2   ||
        return "CH 18"                                                                                               // | || [B.2] T2_R18    ||
    }                                                                                                                // | || [B.2] T2_VE     ||
    if strings.Contains(p, "04_adjectives") || strings.Contains(p, "05_adverbs") ||                                  // | || [B.2] T2_MOD1   ||
        strings.Contains(p, "06_prepositions") || strings.Contains(p, "07_conjunctions") ||                          // | || [B.2] T2_MOD2   ||
        strings.Contains(p, "08_interjections") {                                                                    // | || [B.2] T2_MOD3   ||
        return "CH 19"                                                                                               // | || [B.2] T2_R19    ||
    }                                                                                                                // | || [B.2] T2_ME     ||
    if strings.Contains(p, "/lib/") {                                                                                // | || [B.2] T2_LIB    ||
        return "CH 20"                                                                                               // | || [B.2] T2_R20    ||
    }                                                                                                                // | || [B.2] T2_LE     ||
    return "CH 16"                                                                                                   // | || [B.2] T2_DEF    ||
}                                                                                                                    // | || [B.2] FN_T2E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Deterministic Lexical Repository Walker | Z=0 DISCOVERY ]-------------------------------------+ || [B.3] DISCOVER  ||
// || | DOC: WHAT - Walks `repoRoot` lexically, prunes quarantined directories, and emits sorted `[]FileEntry` records. | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Deterministic lexical ordering guarantees reproducible manuals, manifests, and diffable outputs.    | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Uses `filepath.WalkDir` with `fs.SkipDir` pruning and bounded per-file `MaxFileBytes` reads.        | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Bounded Repository Discovery Engine ([MIN/REQ]) ]-------------------------------------------------- | || [B.3.1] DISC_FN ||
// || | - - [ Group B.3.1.a: Quarantine-Guarded Lexical Discovery ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
// DiscoverRepositoryFiles scans repoRoot, enforces secret quarantine, and returns sorted entries.                   // | || [B.3] DOC_DF1   ||
//   Parameters: repoRoot - directory path to walk; cfg - validated CatalogCfg read bounds.                          // | || [B.3] DOC_DF2   ||
//   Returns: ([]FileEntry, nil) sorted lexically by RelPath, or (nil, err) on bad root/cfg.                         // | || [B.3] DOC_DF3   ||
//   Invariants: Strictly read-only; skips quarantined dirs early via fs.SkipDir; zero secret reads.                 // | || [B.3] DOC_DF4   ||
//   DAR: [E-LANG-0302 | Rollback] on invalid cfg or missing repoRoot directory.                                     // | || [B.3] DOC_DF5   ||
func DiscoverRepositoryFiles(repoRoot string, cfg CatalogCfg) ([]FileEntry, error) {                                 // | || [B.3] FN_DF     ||
    norm := NormalizeCatalogCfg(&cfg)                                                                                // | || [B.3] DF_NORM   ||
    if ValidateCatalogCfg(&norm) != StatusProceed {                                                                  // | || [B.3] DF_VCHK   ||
        return nil, ErrCatalogFault                                                                                  // | || [B.3] DF_VERR   ||
    }                                                                                                                // | || [B.3] DF_VEND   ||
    absRoot, err := filepath.Abs(repoRoot)                                                                           // | || [B.3] DF_ABS    ||
    if err != nil {                                                                                                  // | || [B.3] DF_AERR   ||
        return nil, err                                                                                              // | || [B.3] DF_ARET   ||
    }                                                                                                                // | || [B.3] DF_AEND   ||
    info, err := os.Stat(absRoot)                                                                                    // | || [B.3] DF_STAT   ||
    if err != nil || !info.IsDir() {                                                                                 // | || [B.3] DF_SERR   ||
        return nil, ErrCatalogFault                                                                                  // | || [B.3] DF_SRET   ||
    }                                                                                                                // | || [B.3] DF_SEND   ||
    entries := make([]FileEntry, 0, 256)                                                                             // | || [B.3] DF_SLICE  ||
    walkErr := filepath.WalkDir(absRoot, func(path string, d fs.DirEntry, wErr error) error {                        // | || [B.3] DF_WALK   ||
        if wErr != nil {                                                                                             // | || [B.3] DF_WERR   ||
            return nil                                                                                               // | || [B.3] DF_WSKP   ||
        }                                                                                                            // | || [B.3] DF_WEND   ||
        rel, rErr := filepath.Rel(absRoot, path)                                                                     // | || [B.3] DF_REL    ||
        if rErr != nil || rel == "." {                                                                               // | || [B.3] DF_DOT    ||
            return nil                                                                                               // | || [B.3] DF_DRET   ||
        }                                                                                                            // | || [B.3] DF_DEND   ||
        relSlash := filepath.ToSlash(rel)                                                                            // | || [B.3] DF_SLSH   ||
        if IsQuarantinedPath(relSlash) {                                                                             // | || [B.3] DF_QCHK   ||
            if d.IsDir() {                                                                                           // | || [B.3] DF_QDIR   ||
                return fs.SkipDir                                                                                    // | || [B.3] DF_QSKP   ||
            }                                                                                                        // | || [B.3] DF_QDE    ||
            return nil                                                                                               // | || [B.3] DF_QRET   ||
        }                                                                                                            // | || [B.3] DF_QEND   ||
        if d.IsDir() {                                                                                               // | || [B.3] DF_ISDR   ||
            return nil                                                                                               // | || [B.3] DF_DIGN   ||
        }                                                                                                            // | || [B.3] DF_IDE    ||
        st, sErr := d.Info()                                                                                         // | || [B.3] DF_INFO   ||
        if sErr != nil || !st.Mode().IsRegular() {                                                                   // | || [B.3] DF_REG    ||
            return nil                                                                                               // | || [B.3] DF_RIGN   ||
        }                                                                                                            // | || [B.3] DF_REGE   ||
        isBin := IsBinaryFile(path) || st.Size() > norm.MaxFileBytes                                                 // | || [B.3] DF_BIN    ||
        if isBin && !norm.IncludeBinaries {                                                                          // | || [B.3] DF_NOBN   ||
            return nil                                                                                               // | || [B.3] DF_BIGN   ||
        }                                                                                                            // | || [B.3] DF_BEND   ||
        content, lines, words := readEntryPayload(path, d.Name(), st.Size(), isBin)                                  // | || [B.3] DF_READ   ||
        topDir := ""                                                                                                 // | || [B.3] DF_TOP0   ||
        if slash := strings.IndexByte(relSlash, '/'); slash > 0 {                                                    // | || [B.3] DF_TOP1   ||
            topDir = relSlash[:slash]                                                                                // | || [B.3] DF_TOP2   ||
        }                                                                                                            // | || [B.3] DF_TOPE   ||
        entries = append(entries, FileEntry{                                                                         // | || [B.3] DF_APP    ||
            RelPath: relSlash, FullPath: path, Filename: d.Name(),                                                   // | || [B.3] DF_F1     ||
            Extension: strings.ToLower(filepath.Ext(d.Name())), TopDir: topDir,                                      // | || [B.3] DF_F2     ||
            ChapterID: ClassifyPath(relSlash), IsBinary: isBin,                                                      // | || [B.3] DF_F3     ||
            Lines: lines, Words: words, Bytes: st.Size(), Content: content,                                          // | || [B.3] DF_F4     ||
        })                                                                                                           // | || [B.3] DF_APPE   ||
        return nil                                                                                                   // | || [B.3] DF_OK     ||
    })                                                                                                               // | || [B.3] DF_WLKE   ||
    if walkErr != nil {                                                                                              // | || [B.3] DF_CHK    ||
        return nil, walkErr                                                                                          // | || [B.3] DF_ERR    ||
    }                                                                                                                // | || [B.3] DF_CHKE   ||
    sort.Slice(entries, func(i, j int) bool { return entries[i].RelPath < entries[j].RelPath })                      // | || [B.3] DF_SORT   ||
    return entries, nil                                                                                              // | || [B.3] DF_RET    ||
}                                                                                                                    // | || [B.3] FN_DFE    ||
// readEntryPayload loads text content or formats a concise binary artifact placeholder marker.                      // | || [B.3] DOC_RP1   ||
//   Parameters: path - full path; name - basename; size - byte count; isBin - binary flag.                          // | || [B.3] DOC_RP2   ||
//   Returns: (content, lineCount, wordCount) for FileEntry population.                                              // | || [B.3] DOC_RP3   ||
//   Invariants: Never fails the full walk on a single read glitch; emits bounded markers cleanly.                   // | || [B.3] DOC_RP4   ||
//   DAR: [W-LANG-0303] records unreadable files as inline bracketed diagnostic notes.                               // | || [B.3] DOC_RP5   ||
func readEntryPayload(path, name string, size int64, isBin bool) (string, int, int) {                                // | || [B.3] FN_RP     ||
    if isBin {                                                                                                       // | || [B.3] RP_BIN    ||
        marker := "[Binary Artifact: " + name + "]"                                                                  // | || [B.3] RP_BMK    ||
        return marker, 1, len(strings.Fields(marker))                                                                // | || [B.3] RP_BRET   ||
    }                                                                                                                // | || [B.3] RP_BEND   ||
    raw, err := os.ReadFile(path)                                                                                    // | || [B.3] RP_READ   ||
    if err != nil {                                                                                                  // | || [B.3] RP_ERR    ||
        msg := "[Error reading file: " + err.Error() + "]"                                                           // | || [B.3] RP_EMSG   ||
        return msg, 1, len(strings.Fields(msg))                                                                      // | || [B.3] RP_ERET   ||
    }                                                                                                                // | || [B.3] RP_EEND   ||
    text := string(raw)                                                                                              // | || [B.3] RP_TXT    ||
    lines := 0                                                                                                       // | || [B.3] RP_LN0    ||
    if len(text) > 0 {                                                                                               // | || [B.3] RP_LN1    ||
        lines = strings.Count(text, "\n") + 1                                                                        // | || [B.3] RP_LN2    ||
    }                                                                                                                // | || [B.3] RP_LNE    ||
    return text, lines, len(strings.Fields(text))                                                                    // | || [B.3] RP_RET    ||
}                                                                                                                    // | || [B.3] FN_RPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Finds every OmniCode doc and code file automatically while blocking private secrets.   : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Combines 8 Volumes / 29 Chapters taxonomy, fail-closed quarantine, binary        : || [B.4] INTERMED  ||
// ||   :   sniffing, and deterministic lexical discovery strictly in Go 1.26 stdlib with zero Python runtime.          : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Pure Go Y-Space discovery protocols (`class=go_body.pkg`, zero tests    : || [B.4] ENGINE    ||
// ||   :   and zero Flight Cards leaked) covering both clean-room `omnicode/` and archival root tracks cleanly.        : || [B.4] ENGINE+   ||
// ||   : @body_contract class=go_body.pkg | archetype=operational | subsystems=3 | zero_deps=true | cgo=false          : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=3 | groups=3                 : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Catalog 4x4 DAR Bench   | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Cell-Level 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]------------------+ || [A.0] QA_INDEX  ||
// || | - [class] go_audit.pkg : Zero-dep Go 1.26 catalog 4x4 DAR bench, Signal Triad, DAR map & 16B Proof Sheet.       | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : `VerifyCatalogCalipers` pinning Rev 5, 8 Volumes, 29 Chapters & byte bounds. | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `PreflightCatalog` verifying taxonomy linkage, secret quarantine & faults.   | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `CatalogTriadGate` Signal Triad + 4-Signal Quad & `DAR_MAP` coordinates.     | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Test Bench  : External 4-section `-race` Go test bench (`go test -count=1 -race ./...`).   | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `BuildCatalogProofSheet` (16B POD, 1x eval, earned baton).        | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`archetype=go_pkg_qa`).                | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT (fallback cfg) | -1:ROLLBACK (bounds/rev err) | NULL:HALT (-2/pin).          | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Static Parameter Calipers) | Z=0 CALIBERS ]--------------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Verifies immutable Rev 5, 8-Volume / 29-Chapter counts, file-size bounds & T4 discriminant pins.    | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Refuses to scan repositories if volume/chapter counts or byte ceilings ever drift out of order.     | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Non-mutating pure predicate invoked first inside `PreflightCatalog()` before any runtime walk.      | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Immutable Caliper Verification Predicate ([MIN/REQ]) ]--------------------------------------------- | || [A.1.1] CAL_FN  ||
// || | - - [ Group A.1.1.a: Revision, Taxonomy Counts, Ceilings & T4 Calipers ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
// VerifyCatalogCalipers returns true iff all immutable Block 2 catalog bounds remain consistent.                    // | || [A.1] DOC_CAL   ||
//   Parameters: none (inspects compile-time Block 2 O.3 constants & Volumes/Chapters lengths).                      // | || [A.1] DOC_CAL2  ||
//   Returns: true when Rev 5, 8 Volumes, 29 Chapters, byte bounds & T4 pins all hold.                               // | || [A.1] DOC_CAL3  ||
//   Invariants: Pure non-mutating predicate executed first by PreflightCatalog.                                     // | || [A.1] DOC_CAL4  ||
//   DAR: [E-LANG-0304 | Tryte5 243/0xF3 Halt] trips fail-closed on any caliper drift.                               // | || [A.1] DOC_CAL5  ||
func VerifyCatalogCalipers() bool {                                                                                  // | || [A.1] FN_CAL    ||
    return CatalogInterfaceRev == 5 &&                                                                               // | || [A.1] REV_PIN   ||
        uint32(len(Volumes())) == CatalogVolumeCount &&                                                              // | || [A.1] VOL_PIN   ||
        uint32(len(Chapters())) == CatalogChapterCount &&                                                            // | || [A.1] CHP_PIN   ||
        CatalogMinFileBytes > 0 && CatalogMinFileBytes <= CatalogIdealFileBytes &&                                   // | || [A.1] ENV_LO    ||
        CatalogIdealFileBytes <= CatalogMaxFileBytes && CatalogBinarySniffBytes == 1024 &&                           // | || [A.1] ENV_HI    ||
        CatalogErrOk == 0 && CatalogErrFault != 0 && CatalogErrTripwire != 0 &&                                      // | || [A.1] ERR_PIN   ||
        StatusProceed == 1 && StatusAwait == 0 && StatusRollback == -1 && StatusHalt == -2                         // ==| || [A.1] T4_PIN    ||
}                                                                                                                    // | || [A.1] CAL_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Cell Self-Audit) | Z=0 RUNTIME PROBE ]--------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Runs in-memory `PreflightCatalog` verifying taxonomy linkage, secret quarantine & fault rejection.  | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees `.env` and `cipher.rs` stay quarantined and every chapter links to a real volume.        | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Zero disk I/O pure in-memory checks returning explicit Go error on any drift.                       | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Quarantine & Taxonomy Preflight Self-Audit ([MIN/REQ]) ]------------------------------------------- | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: Nominal Pass, Quarantine & Adversarial Fault Inversion ] - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
// PreflightCatalog executes non-destructive taxonomy, quarantine & fault checks in memory.                          // | || [A.2] DOC_SA    ||
//   Parameters: none.                                                                                               // | || [A.2] DOC_SA2   ||
//   Returns: nil on full pass, or descriptive error mapping to CatalogErrTripwire.                                  // | || [A.2] DOC_SA3   ||
//   Invariants: Read-only, race-safe preflight check with zero filesystem I/O.                                      // | || [A.2] DOC_SA4   ||
//   DAR: [E-LANG-0304 | Tryte5 243/0xF3 Halt] on caliper, linkage, or quarantine drift.                             // | || [A.2] DOC_SA5   ||
func PreflightCatalog() error {                                                                                      // | || [A.2] SELF      ||
    if !VerifyCatalogCalipers() {                                                                                    // | || [A.2] CAL_CHK   ||
        return errors.New("catalog preflight failed: static caliper bounds drifted")                                 // | || [A.2] CAL_ERR   ||
    }                                                                                                                // | || [A.2] CAL_CE    ||
    for _, ch := range Chapters() {                                                                                  // | || [A.2] LINK_LP   ||
        if _, ok := VolumeByID(ch.VolumeID); !ok {                                                                   // | || [A.2] LINK_CHK  ||
            return errors.New("catalog preflight failed: chapter references missing volume")                         // | || [A.2] LINK_ERR  ||
        }                                                                                                            // | || [A.2] LINK_END  ||
    }                                                                                                                // | || [A.2] LINK_LPE  ||
    bad := CatalogCfg{VersionTag: 0, MaxFileBytes: 1}                                                                // | || [A.2] BAD_CFG   ||
    if !IsQuarantinedPath(".env.local") || !IsQuarantinedPath("src/scripture/cipher.rs") ||                          // | || [A.2] Q_CHK1    ||
        !IsQuarantinedPath("_INCOMING/x.txt") || IsQuarantinedPath("README.md") ||                                   // | || [A.2] Q_CHK2    ||
        ValidateCatalogCfg(nil) != StatusRollback || ValidateCatalogCfg(&bad) != StatusRollback {                    // | || [A.2] Q_CHK3    ||
        return errors.New("catalog preflight failed: quarantine or fault invariant drifted")                         // | || [A.2] SA_ERR    ||
    }                                                                                                                // | || [A.2] SA_CE     ||
    return nil                                                                                                     // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Executes `CatalogTriadGate` (`Catch`/`Throw`/`Tripwire`) and maps 4-Signal Quad + O(1) `DAR_MAP`.   | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`StatusHalt`) on broken preflight before Block 5 Flight Cards commit downstream work. | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Composes `PreflightCatalog`, `NormalizeCatalogCfgWithProv`, `ValidateCatalogCfg` & `ProtocolStatus`.| || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Live Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------- | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Triad Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// CatalogTriadGate runs the live Signal Triad returning Proceed, Await, Rollback, or Halt.                          // | || [A.3] DOC_TG    ||
//   Parameters: cfg - optional pointer to caller CatalogCfg (nil resolves via fallback).                            // | || [A.3] DOC_TG2   ||
//   Returns: StatusProceed (+1), StatusAwait (0), StatusRollback (-1), or StatusHalt (-2).                          // | || [A.3] DOC_TG3   ||
//   Invariants: Calls PreflightCatalog first and fails closed on any broken invariant.                              // | || [A.3] DOC_TG4   ||
//   DAR: [E-LANG-0304 | Halt] on preflight fail; [E-LANG-0302 | Rollback] on bad cfg.                               // | || [A.3] DOC_TG5   ||
func CatalogTriadGate(cfg *CatalogCfg) CatalogStatus {                                                               // | || [A.3] TRIAD_FN  ||
    if PreflightCatalog() != nil {                                                                                   // | || [A.3] GATE_WIRE ||
        return StatusHalt                                                                                            // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    norm, prov := NormalizeCatalogCfgWithProv(cfg)                                                                   // | || [A.3] NORM_CALL ||
    if ValidateCatalogCfg(&norm) != StatusProceed {                                                                  // | || [A.3] THROW_CHK ||
        return StatusRollback                                                                                        // | || [A.3] THROW_RET ||
    }                                                                                                                // | || [A.3] THROW_END ||
    if prov == CatalogProvFallback {                                                                                 // | || [A.3] CATCH_FB  ||
        return StatusAwait                                                                                           // | || [A.3] CATCH_AW  ||
    }                                                                                                                // | || [A.3] CATCH_CE  ||
    return StatusProceed                                                                                           // ==| || [A.3] CATCH_OK  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Audit Signal Semantics                              | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_calipers@R20 | A.2=quarantine@R10 | A.3=triad_gate@R15 | A.4=go_test_race@R5                 | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - External Four-Section Go Test Bench | Z=0 UNIT_TESTS ]----------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Binds this package cleanly to `tests/unit/pdf_pipeline_test.go` (`go test -count=1 -race`).         | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Production publishing packages never import `testing` directly.                                     | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Mirrors all 4 sections (`Always Pass`, `Never Fail`, `Invariants & Assertions`, `Emergence`).       | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Companion Race-Checked Go Test Contract ([STD]) ]-------------------------------------------------- | ||[A.4.1] RACE_SPEC||
// || | - - [ Group A.4.1.a: Four-Section Companion Unit Suite Command & Scope ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
// || | Command  : `CGO_ENABLED=0 go vet ./... && go test -count=1 -race ./tests/...`                                   | || [A.4] TEST_CMD  ||
// || | Sections : Always Pass | Never Fail | Invariants & Assertions | Emergence (Quarantine + Clean-Room Routing)     | || [A.4] FOUR_SEC  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesis (Valid vs Sound -> AUDIT --> CLOSING) | Z=0 PROOF_SHEET ]-----+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `CatalogProofSheet` once (1x) over Sec 1..Sec 4 criteria & earned ladder baton.     | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Turns the Ladder-and-Baton in O(1): Block 5 C.1/C.4 consume one baton without re-running preflight. | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - `BuildCatalogProofSheet` releases `EarnedBaton = 1` strictly when `Validity > 0 && T4 >= 0`.        | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Executable 16B Proof Sheet & Earned Baton Synthesizer ([STD]) ]------------------------------------ | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: 1x Criterion Synthesis & Earned Baton Release ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// BuildCatalogProofSheet synthesizes a 16-byte CatalogProofSheet once (1x) across Sec 1..Sec 4.                     // | || [A.5] DOC_PS1   ||
//   Parameters: cfg - optional pointer to caller CatalogCfg passed to CatalogTriadGate.                             // | || [A.5] DOC_PS2   ||
//   Returns: 16B CatalogProofSheet with non-zero EarnedBaton iff Validity > 0 && T4 >= 0.                           // | || [A.5] DOC_PS3   ||
//   Invariants: Single-pass O(1) Proof Sheet consumed once by Block 5 C.1/C.4.                                      // | || [A.5] DOC_PS4   ||
//   DAR: Routes faults to [E-LANG-0302 | Rollback] or [E-LANG-0304 | Halt] cleanly.                                 // | || [A.5] DOC_PS5   ||
func BuildCatalogProofSheet(cfg *CatalogCfg) CatalogProofSheet {                                                     // | || [A.5] FN_PS     ||
    s1 := int8(StatusRollback)                                                                                       // | || [A.5] PS_S1A    ||
    if VerifyCatalogCalipers() {                                                                                     // | || [A.5] PS_S1B    ||
        s1 = int8(StatusProceed)                                                                                     // | || [A.5] PS_S1C    ||
    }                                                                                                                // | || [A.5] PS_S1E    ||
    s2 := int8(StatusRollback)                                                                                       // | || [A.5] PS_S2A    ||
    if PreflightCatalog() == nil {                                                                                   // | || [A.5] PS_S2B    ||
        s2 = int8(StatusProceed)                                                                                     // | || [A.5] PS_S2C    ||
    }                                                                                                                // | || [A.5] PS_S2E    ||
    s3 := int8(CatalogTriadGate(cfg))                                                                                // | || [A.5] PS_S3     ||
    s4 := s2                                                                                                         // | || [A.5] PS_S4     ||
    validOK := s1 > 0 && s2 > 0 && s4 > 0                                                                            // | || [A.5] PS_VOK    ||
    t4 := minInt8Four(s1, s2, s3, s4)                                                                                // | || [A.5] PS_T4     ||
    mask := buildCriteriaMask4(s1 > 0, s2 > 0, s3 >= int8(StatusAwait), s4 > 0)                                      // | || [A.5] PS_MSK    ||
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
    esc := CatalogErrFault                                                                                           // | || [A.5] PS_ESA    ||
    if validOK && t4 >= int8(StatusAwait) {                                                                          // | || [A.5] PS_CLR    ||
        baton = 1                                                                                                    // | || [A.5] PS_BT1    ||
        esc = CatalogErrOk                                                                                           // | || [A.5] PS_ES0    ||
    } else if t4 <= int8(StatusHalt) {                                                                               // | || [A.5] PS_HLT    ||
        esc = CatalogErrTripwire                                                                                     // | || [A.5] PS_ES2    ||
    }                                                                                                                // | || [A.5] PS_CLRE   ||
    return CatalogProofSheet{                                                                                        // | || [A.5] PS_RET    ||
        EarnedBaton: baton, CriteriaMask: mask, EscalationCode: esc,                                                 // | || [A.5] PS_F1     ||
        Sec1Verify: s1, Sec2Validate: s2, Sec3Triad: s3, Sec4Emerge: s4,                                             // | || [A.5] PS_F2     ||
        Validity: validity, Soundness: soundness, T4Verdict: t4, Reserved: 0,                                        // | || [A.5] PS_F3     ||
    }                                                                                                              // ==| || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// minInt8Four returns the monotone meet across four signed int8 section verdicts.                                   // | || [A.5] DOC_MN    ||
//   Parameters: a, b, c, d - signed T4 section verdicts.                                                            // | || [A.5] DOC_MN2   ||
//   Returns: minimum value across a..d.                                                                             // | || [A.5] DOC_MN3   ||
//   Invariants: Pure branchless-style helper used by BuildCatalogProofSheet.                                        // | || [A.5] DOC_MN4   ||
//   DAR: Preserves lowest fault state (-2 Halt < -1 Rollback < 0 Await < +1 Proceed).                               // | || [A.5] DOC_MN5   ||
func minInt8Four(a, b, c, d int8) int8 {                                                                             // | || [A.5] FN_MN     ||
    m := a                                                                                                           // | || [A.5] MN_A      ||
    if b < m {                                                                                                       // | || [A.5] MN_B1     ||
        m = b                                                                                                        // | || [A.5] MN_B2     ||
    }                                                                                                                // | || [A.5] MN_BE     ||
    if c < m {                                                                                                       // | || [A.5] MN_C1     ||
        m = c                                                                                                        // | || [A.5] MN_C2     ||
    }                                                                                                                // | || [A.5] MN_CE     ||
    if d < m {                                                                                                       // | || [A.5] MN_D1     ||
        m = d                                                                                                        // | || [A.5] MN_D2     ||
    }                                                                                                                // | || [A.5] MN_DE     ||
    return m                                                                                                         // | || [A.5] MN_RET    ||
}                                                                                                                    // | || [A.5] FN_MNE    ||
// buildCriteriaMask4 encodes four boolean section gates into a 4-bit CriteriaMask (0x000F clean).                   // | || [A.5] DOC_CM    ||
//   Parameters: b1..b4 - pass flags for Sections 1..4.                                                              // | || [A.5] DOC_CM2   ||
//   Returns: uint16 bitmask with bits 0..3 set.                                                                     // | || [A.5] DOC_CM3   ||
//   Invariants: Pure O(1) bit encoder.                                                                              // | || [A.5] DOC_CM4   ||
//   DAR: Bit gaps pinpoint failing Proof Sheet sections cleanly.                                                    // | || [A.5] DOC_CM5   ||
func buildCriteriaMask4(b1, b2, b3, b4 bool) uint16 {                                                                // | || [A.5] FN_CM     ||
    var mask uint16                                                                                                  // | || [A.5] CM_0      ||
    if b1 {                                                                                                          // | || [A.5] CM_1A     ||
        mask |= 0x0001                                                                                               // | || [A.5] CM_1B     ||
    }                                                                                                                // | || [A.5] CM_1E     ||
    if b2 {                                                                                                          // | || [A.5] CM_2A     ||
        mask |= 0x0002                                                                                               // | || [A.5] CM_2B     ||
    }                                                                                                                // | || [A.5] CM_2E     ||
    if b3 {                                                                                                          // | || [A.5] CM_3A     ||
        mask |= 0x0004                                                                                               // | || [A.5] CM_3B     ||
    }                                                                                                                // | || [A.5] CM_3E     ||
    if b4 {                                                                                                          // | || [A.5] CM_4A     ||
        mask |= 0x0008                                                                                               // | || [A.5] CM_4B     ||
    }                                                                                                                // | || [A.5] CM_4E     ||
    return mask                                                                                                      // | || [A.5] CM_RET    ||
}                                                                                                                    // | || [A.5] FN_CME    ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms secret blocks and chapter counts are intact before scanning any folder.       : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs calipers, zero-I/O `PreflightCatalog`, Signal Triad, `DAR_MAP`, and        : || [A.6] INTERMED  ||
// ||   :   companion `-race` 4-section Go unit suites cleanly under `class=go_audit.pkg` (`archetype=go_pkg_qa`).      : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-external-dep Go 1.26 DAR airlock locking 4-Signal Quad, Valid /    : || [A.6] ENGINE    ||
// ||   :   Sound 16B Proof Sheet & fail-closed quarantine ahead of Block 5 Sandwich Flight Card execution.             : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `BuildCatalogFlightCard`, `ExecuteCatalogCfg`, `IsCatalogReady`. | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : Live Double-Rail / Tryte5 projectors + 4 safe-stop positions.    | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `CatalogModuleID`, `CatalogSealed` & Block 4 A.5 proof ref.      | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `CanCommitCatalog`, `CommitCatalogCfg` & closing contract.       | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Flight Card, Execution & Readiness Probes | Z=0 EXEC ]-------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `BuildCatalogProofSheet` once (1x), stamps `CatalogFlightCard` & exposes readiness.    | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect guarantees no catalog walk commits until Block 4 clears `>= StatusAwait`.           | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `BuildCatalogFlightCard`, `ExecuteCatalogCfg`, `IsCatalogReady` & `CatalogStatusLabel`.             | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Flight Card & Audit-Gated Execution Port ([MIN/REQ]) ]---------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Execution & Non-Panicking Readiness Handshake ] - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
// BuildCatalogFlightCard populates a CatalogFlightCard once (1x) from Block 4 A.5 Proof Sheet.                      // | || [C.1] DOC_FC    ||
//   Parameters: cfg - optional pointer to caller CatalogCfg.                                                        // | || [C.1] DOC_FC2   ||
//   Returns: CatalogFlightCard with BatonMask=0x01 strictly when ps.EarnedBaton != 0.                               // | || [C.1] DOC_FC3   ||
//   Invariants: Evaluates BuildCatalogProofSheet once (1x); zero double preflight.                                  // | || [C.1] DOC_FC4   ||
//   DAR: Carries EscalationCode for [E-LANG-0302 | Rollback] or [E-LANG-0304 | Halt].                               // | || [C.1] DOC_FC5   ||
func BuildCatalogFlightCard(cfg *CatalogCfg) CatalogFlightCard {                                                     // | || [C.1] FN_FC     ||
    norm, prov := NormalizeCatalogCfgWithProv(cfg)                                                                   // | || [C.1] FC_NORM   ||
    ps := BuildCatalogProofSheet(cfg)                                                                                // | || [C.1] FC_GATE   ||
    card := CatalogFlightCard{                                                                                       // | || [C.1] FC_LIT    ||
        DarCode: uint32(ps.EscalationCode), MacroCPI: ps.Sec2Validate,                                               // | || [C.1] FC_DAR    ||
        MicroSI: ps.T4Verdict, Provenance: prov,                                                                     // | || [C.1] FC_MS     ||
    }                                                                                                                // | || [C.1] FC_END    ||
    if ps.EarnedBaton != 0 {                                                                                         // | || [C.1] FC_IFOK   ||
        card.Resolved = norm                                                                                         // | || [C.1] FC_RES    ||
        card.BatonMask = 0x01                                                                                        // | || [C.1] FC_BATON  ||
    }                                                                                                                // | || [C.1] FC_ENDIF  ||
    return card                                                                                                      // | || [C.1] FC_RET    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
// ExecuteCatalogCfg gates catalog configuration once (1x) through Block 4 BuildCatalogProofSheet.                   // | || [C.1] DOC_EX    ||
//   Parameters: cfg - optional pointer to caller CatalogCfg.                                                        // | || [C.1] DOC_EX2   ||
//   Returns: (CatalogCfg, nil) on earned baton, or (zero, ErrCatalogFault) on refusal.                              // | || [C.1] DOC_EX3   ||
//   Invariants: Sandwich-Effect gate refusing execution whenever EarnedBaton == 0.                                  // | || [C.1] DOC_EX4   ||
//   DAR: [E-LANG-0302 | Rollback] or [E-LANG-0304 | Halt] mapped via ErrCatalogFault.                               // | || [C.1] DOC_EX5   ||
func ExecuteCatalogCfg(cfg *CatalogCfg) (CatalogCfg, error) {                                                        // | || [C.1] FN_EX     ||
    if BuildCatalogProofSheet(cfg).EarnedBaton != 0 {                                                                // | || [C.1] EX_OKCHK  ||
        return NormalizeCatalogCfg(cfg), nil                                                                         // | || [C.1] EX_OK     ||
    }                                                                                                                // | || [C.1] EX_END    ||
    return CatalogCfg{}, ErrCatalogFault                                                                             // | || [C.1] EX_ERR    ||
}                                                                                                                    // | || [C.1] FN_EXE    ||
// IsCatalogReady returns true when BuildCatalogProofSheet(nil) earns a non-zero baton (1x).                         // | || [C.1] DOC_RDY   ||
//   Parameters: none (evaluates nominal fallback readiness once).                                                   // | || [C.1] DOC_RDY2  ||
//   Returns: true when EarnedBaton != 0, else false.                                                                // | || [C.1] DOC_RDY3  ||
//   Invariants: Non-panicking, read-only O(1) readiness probe.                                                      // | || [C.1] DOC_RDY4  ||
//   DAR: Returns false on [E-LANG-0304 | Tryte5 243/0xF3 Halt] preflight failure.                                   // | || [C.1] DOC_RDY5  ||
func IsCatalogReady() bool {                                                                                         // | || [C.1] FN_RDY    ||
    return BuildCatalogProofSheet(nil).EarnedBaton != 0                                                              // | || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
// CatalogStatusLabel returns "READY" or "UNAVAILABLE" for lightweight startup diagnostics.                          // | || [C.1] DOC_STS   ||
//   Parameters: none (delegates directly to IsCatalogReady).                                                        // | || [C.1] DOC_STS2  ||
//   Returns: "READY" on earned baton, else "UNAVAILABLE".                                                           // | || [C.1] DOC_STS3  ||
//   Invariants: Pure status formatter with zero side effects.                                                       // | || [C.1] DOC_STS4  ||
//   DAR: Emits "UNAVAILABLE" whenever [E-LANG-0304 | Halt] trips.                                                   // | || [C.1] DOC_STS5  ||
func CatalogStatusLabel() string {                                                                                   // | || [C.1] FN_STS    ||
    if IsCatalogReady() {                                                                                            // | || [C.1] STS_CHK   ||
        return "READY"                                                                                               // | || [C.1] STS_OK    ||
    }                                                                                                                // | || [C.1] STS_END   ||
    return "UNAVAILABLE"                                                                                             // | || [C.1] STS_BAD   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects Block 4 proof onto 4 safe-stop T4 positions and Macro CPI- <-> Micro -SI diagnostics.      | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping comes first so callers observe exact exit states without silent secret leaks.         | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Non-`+1:PROCEED` outcomes reverse-walk `Closing <-- Audit <-- Body` back to Block 2/1 ruler.        | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Double-Rail Walk ([MIN/REQ]) ]---------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits & Reverse-Walk Rails ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Verified +1:STANDARD 0-dep Go catalog: 8 Vols, 29 Chapters & quarantine green )     | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Clean fallback config holding calmly at rest with zero external I/O )               | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Failing bounds, missing repoRoot, or bad rev -> Closing <-- Audit )                 | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Broken caliper or quarantine drift locks catalog closed fail-closed )               | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
// ProjectCatalogRailLabel projects a CatalogFlightCard onto its Double-Rail posture string.                         // | || [C.2] DOC_PRL   ||
//   Parameters: card - value copy of CatalogFlightCard from BuildCatalogFlightCard.                                 // | || [C.2] DOC_PRL2  ||
//   Returns: "CLEAR:PROCEED", "CLEAR:AWAIT", "THROW:ROLLBACK", or "TRIP:HALT".                                      // | || [C.2] DOC_PRL3  ||
//   Invariants: Pure total function over (MacroCPI, MicroSI); never panics.                                         // | || [C.2] DOC_PRL4  ||
//   DAR: Maps [E-LANG-0304 | Halt] -> "TRIP:HALT", [E-LANG-0302 | Rollback] -> "THROW:ROLLBACK".                    // | || [C.2] DOC_PRL5  ||
func ProjectCatalogRailLabel(card CatalogFlightCard) string {                                                        // | || [C.2] FN_PRL    ||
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
// ProjectCatalogTryte5 projects a CatalogFlightCard onto its Track 0 Tryte5 sentinel (243..249).                    // | || [C.2] DOC_PT5   ||
//   Parameters: card - value copy of CatalogFlightCard to project onto Tryte5.                                      // | || [C.2] DOC_PT52  ||
//   Returns: 246 (PROCEED), 245 (AWAIT), 249 (ROLLBACK), or 243 (HALT).                                             // | || [C.2] DOC_PT53  ||
//   Invariants: Pure total mapping aligned to Track 0 Tryte5 sentinel table.                                        // | || [C.2] DOC_PT54  ||
//   DAR: Maps [E-LANG-0304] -> 243, [E-LANG-0302] -> 249, [W-LANG-0303] -> 245.                                     // | || [C.2] DOC_PT55  ||
func ProjectCatalogTryte5(card CatalogFlightCard) uint8 {                                                            // | || [C.2] FN_PT5    ||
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
// || | DOC: WHAT - Publishes `CatalogModuleID` matching Block 1 `@id` and `CatalogSealed` earned joint baton.          | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives upper `render` and `driver` packages an O(1) compile-time baton and identity string.          | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of commit verification.    | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity Constant & Earned Baton ([MIN/REQ]) ]---------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Module ID & Sealed Baton ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
// CatalogModuleID publishes the dot-separated module identity matching Block 1 @id.                                 // | || [C.3] DOC_ID    ||
const CatalogModuleID string = "omnicode.track7.publishing.pdf_pipeline.catalog"                                     // | || [C.3] SEAL_ID   ||
// CatalogSealed is the earned compile-time joint baton certifying Block 1..5 closure (1).                           // | || [C.3] DOC_SLD   ||
const CatalogSealed uint32 = 1                                                                                     // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law via `CanCommitCatalog` / `CommitCatalogCfg` and declares `@closing_contract`.   | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Ensures normalized configs commit ONLY on verified `+1:PROCEED` or `0:AWAIT` with earned baton.     | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `CanCommitCatalog` checks POD pins in O(1); `CommitCatalogCfg` returns `(CatalogCfg, error)`.       | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Config Emitter ([STD]) ]--------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On / Rest Predicate & Atomic Commit Gate ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
// CanCommitCatalog returns true strictly when card satisfies Commit Law invariants cleanly.                         // | || [C.4] DOC_CAN   ||
//   Parameters: card - value copy of CatalogFlightCard seeking commit clearance.                                    // | || [C.4] DOC_CAN2  ||
//   Returns: true iff CatalogSealed==1, BatonMask!=0, DarCode==0, MacroCPI>0, MicroSI>=0 & pad==0.                  // | || [C.4] DOC_CAN3  ||
//   Invariants: Pure O(1) Commit Law predicate; never mutates state.                                                // | || [C.4] DOC_CAN4  ||
//   DAR: Refusal triggers [E-LANG-0302 | Rollback] or [E-LANG-0304 | Halt] in CommitCatalogCfg.                     // | || [C.4] DOC_CAN5  ||
func CanCommitCatalog(card CatalogFlightCard) bool {                                                                 // | || [C.4] FN_CAN    ||
    return CatalogSealed == 1 && CatalogModuleID != "" &&                                                            // | || [C.4] CAN_SLD   ||
        card.BatonMask != 0 && card.DarCode == 0 &&                                                                  // | || [C.4] CAN_BTN   ||
        card.MacroCPI > 0 && card.MicroSI >= int8(StatusAwait) && card.Reserved == 0                               // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
// CommitCatalogCfg verifies CanCommitCatalog before emitting the resolved CatalogCfg.                               // | || [C.4] DOC_CMT   ||
//   Parameters: card - value copy of CatalogFlightCard produced by BuildCatalogFlightCard.                          // | || [C.4] DOC_CMT2  ||
//   Returns: (card.Resolved, nil) on pass_on/rest, or (zero, ErrCatalogFault) on refusal.                           // | || [C.4] DOC_CMT3  ||
//   Invariants: Atomic Commit Law gate blocking unverified downstream config promotion.                             // | || [C.4] DOC_CMT4  ||
//   DAR: [E-LANG-0302 | Rollback] / [E-LANG-0304 | Halt] on Commit Law refusal.                                     // | || [C.4] DOC_CMT5  ||
func CommitCatalogCfg(card CatalogFlightCard) (CatalogCfg, error) {                                                  // | || [C.4] FN_CMT    ||
    if !CanCommitCatalog(card) {                                                                                     // | || [C.4] CMT_CHK   ||
        return CatalogCfg{}, ErrCatalogFault                                                                         // | || [C.4] CMT_ERR   ||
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
// ||   : For Everyday Builders: Confirms secret blocks and chapter catalogs are intact before scanning any directory.  : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Pairs Double-Rail Macro/Micro reporting, Sandwich execution, readiness probes,   : || [C.5] INTERMED  ||
// ||   :   and 4-level Subsection->Group closing contracts at `+1:STANDARD` for `internal/catalog`.                    : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-external-dep Go 1.26 Block 5 port publishing `CatalogModuleID`,    : || [C.5] ENGINE    ||
// ||   :   `CatalogSealed`, `CatalogFlightCard` & derived ALGO-02 V2 3rd key with zero CGO or Python coupling.         : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Calipers, quarantine & triad gate clear; CatalogFlightCard commits live.   : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Fallback config holds calmly at rest with zero panic or secret access.     : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk Closing <-- Audit <-- Body isolates bad rev or byte ceiling.  : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken caliper or quarantine drift locks catalog closed fail-closed.       : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Ezekiel 16:8 (open:WEB) [C85.120[0000-]]                                                 : || [C.5] 3RD_KEY   ||
// ||   :   "Now when I passed by you, and looked at you, behold, your time was the time of love; and I spread..."      : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
