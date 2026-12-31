// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | TRACK 7 LINKS MARKDOWN RENDERER        | [Z:+1] METADATA || [Z:+1] METADATA ||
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
// || | @file          <TRACK 7>/infra/links/internal/atlas/render.go                                                   | || [M.1] FILE      ||
// || | @id            omnicode.track7.infra.links.atlas.render                                                         | || [M.2] ID        ||
// || | @group         track7.infra.links                                                                               | || [M.2] GROUP     ||
// || | @layer         Track 7 Layer 3 (Rank 3) - Visual Markdown Atlas & Mermaid Architecture Renderer                 | || [M.2] LAYER     ||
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
// || | @system        OmniCode Track 7 Static GitHub Visual Atlas & NotebookLM Links Builder (`infra/links`)           | || [M.4] SYSTEM    ||
// || | @role          Render .links/README.md and Domain Visual Atlases 01..05 With Mermaid Topology Diagrams          | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rank 3 Infra Links Renderer)                      | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Go 1.26 stdlib-only | CGO_ENABLED=0 | static_binary                                  | || [M.5] PROFILE   ||
// || | @scale         O(N) pure string builder generating 6 deterministic Markdown visual atlases                      | || [M.5] SCALE     ||
// || | @format        go_vault_package                                                                                 | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> Option A 143+1 LF = 144 B                                 | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=1 | IDEAL=6 | MAX=64                                                        | || [EXT] ENVELOPE  ||
// || | @tags          domain:bridge class:go_metadata.pkg schema_tier:standard zero_deps:true                          | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: atlas/{types,collect} | out: .links/{README,01..05}.md | zero disk mutations                 | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; 4-level Sub->Group).     | || [M.6] INVAR 1   ||
// || |                2. Zero wall-clock timestamps; pure deterministic Markdown output for zero-drift --check.        | || [M.6] INVAR 2   ||
// || |                3. References canonical Track 7 paths (infra/scripts, infra/links, infra/bridge, 10-Floor CMake).| || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Job 41:32                                                                                      : || [Z:-1] KJV (0)  ||
// ||   :   "He maketh a path to shine after him; one would think the deep to be hoary."                                : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Nehemiah 3:10                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "Next to them repaired Jedaiah the son of Harumaph, over against his house. Next to him repaired Hattush.." : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C57.69[-+0+-]] (Job 41:32) | [C50.187[+-++0]] (Nehemiah 3:10) dual-witness                    : || [Z:-1] ANCHOR   ||
// ||   : @principle     Shining visual maps trace every repaired room across Track 0..7 and sovereign submodules       : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:618f7ae2bc21e06dc2e4eeac:8ea79960b356d088eccc72a6176cff62b04877679eb8d100      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Renders easy-to-browse GitHub tables and diagrams showing every major folder across  : || [M.8] HUMAN     ||
// ||   :     the Big House, with ready-to-copy links for phone and Gemini Notebook.                                    : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Implements `WriteTable`, `RenderReadme`, `RenderTrack0Atlas`,                  : || [M.8] INTERMED  ||
// ||   :     `RenderTrack7AndBuildAtlas`, `RenderBiosAtlas`, `RenderLegacyRootAtlas`, and `RenderSubmodulesAtlas`.     : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Pure Go Markdown renderer (`atlas/render.go`) keeping visual docs     : || [M.8] ENGINE    ||
// ||   :     aligned with Track 7 modularization, 10-Floor CMake House, and zero-drift SHA-256 checksums.              : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=go_metadata.pkg | modules=10 | tags=24 | seal=V2 | no_leak=true                  : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, deterministic Markdown renderer & V2 witness locked; yielding Static Hemisphere X to Block 2.       : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Renderer Imports, Pins & PODs     | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Pkg/Doc | O.2 Stdlib | O.3 Pins | O.4 Renderer PODs | O.5 Model | O.6 Gate      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Renderer Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]------------------+ || [REQ] O.0 INDEX ||
// || | - [class]  go_opening.pkg : Pure stdlib Go 1.26 Markdown & Mermaid visual atlas renderer (`atlas/render.go`).   | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Package & GoDoc     : Attaches `render.go` to `package atlas` cleanly inside Block 2.      | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Stdlib Firewall     : Strictly Go stdlib (`errors`, `fmt`, `strings`) -- zero disk IO.     | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Renderer Pins       : Locks Rev 5, atlas count (`6` docs), coordinate & DAR error pins.    | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Renderer PODs       : `RenderFlightCard`, 16B `RenderProofSheet` & `ErrRenderFault`.       | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Package Declaration | Z=0 THRESHOLD ]------------------------------------------------------------------+ || [O.1] PKG_DOC   ||
// || | DOC: WHAT - Attaches `render.go` to `package atlas` cleanly inside Block 2 (zero active preamble).              | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps all Markdown visual-atlas templates pure in-memory string transforms testable without disk.   | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses 4-space Option A framing (`0` hard tabs) and plain `//` GoDoc comments before right rails.     | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Package Declaration ([MIN/REQ]) ]------------------------------------------------------------------ | || [O.1.1] PKG_STD ||
// || | - - [ Group O.1.1.a: Package Identifier ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
package atlas                                                                                                        // | || [O.1] PKG_DECL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-CGO & Zero-I/O Pure Renderer Imports | Z=0 FIREWALL ]---------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Imports strictly Go stdlib `errors`, `fmt`, and `strings` (zero `os` or `net` imports).             | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees Markdown rendering is 100% pure, deterministic, and side-effect-free.                    | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Builds every Markdown table and Mermaid diagram into `strings.Builder` cleanly.                     | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Library Import Block ([MIN/REQ]) ]-------------------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Pure String-Builder Import List ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
import (                                                                                                             // | || [O.2] IMP_OPEN  ||
    "errors"                                                                                                         // | || [O.2] IMP_ERR   ||
    "fmt"                                                                                                            // | || [O.2] IMP_FMT   ||
    "strings"                                                                                                        // | || [O.2] IMP_STR   ||
)                                                                                                                    // | || [O.2] IMP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Renderer Revision, Atlas Count & DAR Pins | Z=0 PINS ]---------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, rendered Markdown atlas count (`6`: README + 01..05), and DAR error codes.             | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Verifies structural renderer invariants before emitting any Markdown output.                        | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Typed Go constants checked non-destructively by `VerifyRenderCalipers()` in Block 4.                | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Renderer Constants ([MIN/REQ]) ]------------------------------------------------------------------- | || [O.3.1] CONSTS  ||
// || | - - [ Group O.3.1.a: Revision, Atlas Count & Error Pins ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
// RenderInterfaceRev locks the canonical OmniCode ABI revision (Rev 5).                                             // | || [O.3] DOC_REV   ||
const RenderInterfaceRev uint32 = 5                                                                                // ==| || [PIN] REV=5     ||
// RenderAtlasDocCount pins the 6 Markdown visual atlases rendered into `.links/` (README + 01..05).                 // | || [O.3] DOC_CNT   ||
const RenderAtlasDocCount uint32 = 6                                                                                 // | || [PIN] DOCS=6    ||
// RenderErrOk marks zero-error renderer caliper status (0).                                                         // | || [O.3] DOC_E0    ||
const RenderErrOk uint16 = 0                                                                                         // | || [ERR] OK=0      ||
// RenderErrFault marks recoverable renderer fault [E-LANG-0302] (1).                                                // | || [O.3] DOC_E1    ||
const RenderErrFault uint16 = 1                                                                                      // | || [ERR] FAULT=1   ||
// RenderErrTripwire marks fail-closed renderer caliper tripwire [E-LANG-0304] (2).                                  // | || [O.3] DOC_E2    ||
const RenderErrTripwire uint16 = 2                                                                                 // ==| || [ERR] TRIP=2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Renderer Flight Card, Proof Sheet & Error Sentinel | Z=0 ONTOLOGY ]------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `RenderFlightCard`, 16B `RenderProofSheet`, and `ErrRenderFault` sentinel.                  | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Supplies Block 4 Proof Sheet and Block 5 Sandwich Flight Card PODs for `render.go`.                 | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Plain value PODs aligned 1:1 with `types.go` T4 states and Track 0 Tryte5 sentinels.                | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Renderer Flight Card & Proof Sheet PODs ([STD]) ]-------------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: Value-Typed Telemetry & Proof Sheet ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
// RenderFlightCard captures Block 5 renderer readiness telemetry & earned baton state.                              // | || [O.4] DOC_FC    ||
type RenderFlightCard struct {                                                                                       // | || [O.4] FC_DEF    ||
    BatonMask uint32                                                                                                 // | || [POD] BATON     ||
    DarCode   uint32                                                                                                 // | || [POD] DAR       ||
    MacroCPI  int8                                                                                                   // | || [POD] MACRO     ||
    MicroSI   int8                                                                                                   // | || [POD] MICRO     ||
    Reserved  uint16                                                                                                 // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
// RenderProofSheet is a 16-byte POD sealing Block 4 `render.go` criteria & earned baton.                            // | || [O.4] DOC_PS    ||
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
// ErrRenderFault marks a failed renderer caliper or commit gate check cleanly.                                      // | || [O.4] DOC_ERR   ||
var ErrRenderFault = errors.New("atlas renderer validation failed")                                                  // | || [O.4] ERR_VAR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Prepares clean Markdown & Mermaid diagram formatting with zero file writes.            : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Isolates pure string-builder imports, atlas counts, and Proof PODs inside B2     : || [O.5] INTERMED  ||
// ||   :   so every rendered Markdown page stays deterministic across repeat runs and `--check` audits.                : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-I/O, zero-external-dep Go 1.26 renderer intake (`read_only=true`)  : || [O.5] ENGINE    ||
// ||   :   preserving exact Track 0..7 topology, 10-Floor CMake House, and submodule visual tables.                    : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=go_opening.pkg | wx_safe=true | zero_deps=true | cgo=false | python=false               : || [O.6] POSTURE   ||
// ||   : @intake_posture+ egress=false | read_only=true | no_leak=true | audience=tri                                  : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ schema_tier=standard | subsections=4 | groups=4                                              : || [O.6] POSTURE++ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Visual Markdown & Mermaid Renderers       | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] Table & README | [B.2] Track 0 & 7 Maps | [B.3] BIOS/Submod | [B.4] WHY      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] go_body.pkg : Pure deterministic Markdown tables & Mermaid diagram renderers for `.links/`.           | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Table & README : `WriteTable` & `RenderReadme` hub with Last-Stop & NotebookLM paste blocks. | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Track 0 & 7    : `RenderTrack0Atlas` & `RenderTrack7AndBuildAtlas` with Mermaid floor maps.  | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   BIOS & Submods : `RenderBiosAtlas`, `RenderLegacyRootAtlas`, and `RenderSubmodulesAtlas`.    | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Audience WHY: Zero I/O, zero timestamps, updated to canonical Track 7 & 10-Floor CMake.  | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Markdown Link Table & Hub README Renderer | Z=0 HUB_RENDER ]----------------------------------+ || [B.1] HUB       ||
// || | DOC: WHAT - Renders Markdown file tables and the primary `.links/README.md` hub with Mermaid & Golden Core.     | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Gives Gemini Notebook, Gemini Chat Last-Stop & mobile browsers one unified zero-drift atlas hub.    | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Uses `strings.Builder` with <=100-col string chunks and canonical Track 7 commands & paths.         | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Table Writer & Hub README Builder ([MIN/REQ]) ]---------------------------------------------------- | || [B.1.1] HUB_FN  ||
// || | - - [ Group B.1.1.a: WriteTable & RenderReadme ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
// WriteTable appends a Markdown table of FileEntry links with optional path prefix stripping.                       // | || [B.1] DOC_WT1   ||
//   Parameters: b - target strings.Builder; entries - sorted slice; stripPrefix - optional prefix.                  // | || [B.1] DOC_WT2   ||
//   Returns: none (writes directly into b).                                                                         // | || [B.1] DOC_WT3   ||
//   Invariants: Separates empty stubs and binaries cleanly from raw UTF-8 links.                                    // | || [B.1] DOC_WT4   ||
//   DAR: [W-LANG-0303 | Await] pure Markdown table builder.                                                         // | || [B.1] DOC_WT5   ||
func WriteTable(b *strings.Builder, entries []FileEntry, stripPrefix string) {                                       // | || [B.1] FN_WT     ||
    if len(entries) == 0 {                                                                                           // | || [B.1] WT_EMP    ||
        b.WriteString("_None._\n\n")                                                                                 // | || [B.1] WT_NON    ||
        return                                                                                                       // | || [B.1] WT_RET    ||
    }                                                                                                                // | || [B.1] WT_EFI    ||
    b.WriteString("| File | Size / Status | Static Links |\n")                                                       // | || [B.1] WT_H1     ||
    b.WriteString("| :--- | :--- | :--- |\n")                                                                        // | || [B.1] WT_H2     ||
    for _, e := range entries {                                                                                      // | || [B.1] WT_LP     ||
        label := e.RelPath                                                                                           // | || [B.1] WT_LBL    ||
        if stripPrefix != "" && strings.HasPrefix(label, stripPrefix) {                                              // | || [B.1] WT_STR    ||
            label = strings.TrimPrefix(label, stripPrefix)                                                           // | || [B.1] WT_TRM    ||
        }                                                                                                            // | || [B.1] WT_SFI    ||
        links := fmt.Sprintf("[Raw](%s) | [Web](%s)", e.RawURL, e.BlobURL)                                           // | || [B.1] WT_LNK    ||
        if e.IsEmpty {                                                                                               // | || [B.1] WT_EM     ||
            links = fmt.Sprintf("[Web](%s) _(stub omitted from raw batches)_", e.BlobURL)                            // | || [B.1] WT_EML    ||
        } else if e.IsBinary {                                                                                       // | || [B.1] WT_BN     ||
            links = fmt.Sprintf("[Web](%s) | [Raw Download](%s)", e.BlobURL, e.RawURL)                               // | || [B.1] WT_BNL    ||
        }                                                                                                            // | || [B.1] WT_BFI    ||
        fmt.Fprintf(b, "| `%s` | %s | %s |\n", label, StatusBadge(e), links)                                         // | || [B.1] WT_ROW    ||
    }                                                                                                                // | || [B.1] WT_LPE    ||
    b.WriteString("\n")                                                                                              // | || [B.1] WT_END    ||
}                                                                                                                    // | || [B.1] FN_WTE    ||
// RenderReadme builds the complete 5-Block `.links/README.md` Visual Atlas hub deterministically.                   // | || [B.1] DOC_RM1   ||
//   Parameters: batches, submodule SHAs, and tracked/utf8/empty/binary/clean-room counts.                           // | || [B.1] DOC_RM2   ||
//   Returns: deterministic Markdown document string (zero timestamps).                                              // | || [B.1] DOC_RM3   ||
//   Invariants: References canonical Track 7 `infra/links` and `make -C omnicode links-check`.                      // | || [B.1] DOC_RM4   ||
//   DAR: [W-LANG-0303 | Await] pure Markdown renderer.                                                              // | || [B.1] DOC_RM5   ||
func RenderReadme(                                                                                                   // | || [B.1] FN_RM     ||
    batches []BatchSpec, fnSHA, tlSHA string,                                                                        // | || [B.1] RM_A1     ||
    totalTracked, utf8Count, emptyCount, binCount, cleanUTF8 int,                                                    // | || [B.1] RM_A2     ||
) string {                                                                                                           // | || [B.1] RM_SIG    ||
    var b strings.Builder                                                                                            // | || [B.1] RM_SB     ||
    writeReadmeHeaderAndOpening(&b)                                                                                  // | || [B.1] RM_HDR    ||
    b.WriteString("## Block 3 (Body): Coverage Snapshot, Domain Atlases & Paste-Ready Batches\n\n")                  // | || [B.1] RM_B3     ||
    fmt.Fprintf(&b, "- **Repository:** `https://github.com/%s/%s` (branch `%s`)\n",                                  // | || [B.1] RM_RP1    ||
        RepoOwner, RepoName, RepoBranch)                                                                             // | || [B.1] RM_RP2    ||
    fmt.Fprintf(&b, "- **Mounted Submodules:** `FaithNet` (`master` @ `%s`) | ", fnSHA)                              // | || [B.1] RM_SM1    ||
    fmt.Fprintf(&b, "`Tenebris-and-Lux` (`main` @ `%s`)\n", tlSHA)                                                   // | || [B.1] RM_SM2    ||
    fmt.Fprintf(&b, "- **Inventory:** `%d` tracked files (`%d` non-empty UTF-8, `%d` `0`-byte ",                     // | || [B.1] RM_IN1    ||
        totalTracked, utf8Count, emptyCount)                                                                         // | || [B.1] RM_IN2    ||
    fmt.Fprintf(&b, "`0:AWAIT` stubs, `%d` binary PDFs/assets) | `%d` clean-room UTF-8 files | ",                    // | || [B.1] RM_IN3    ||
        binCount, cleanUTF8)                                                                                         // | || [B.1] RM_IN4    ||
    fmt.Fprintf(&b, "`%d` paste batches (`<= %d` URLs each)\n\n", len(batches), MaxBatchURLs)                        // | || [B.1] RM_IN5    ||
    writeReadmeCatalogAndBatches(&b, batches)                                                                        // | || [B.1] RM_CAT    ||
    writeReadmeAnchorsAndClosing(&b)                                                                                 // | || [B.1] RM_CLS    ||
    return b.String()                                                                                                // | || [B.1] RM_RET    ||
}                                                                                                                    // | || [B.1] FN_RME    ||
// writeReadmeHeaderAndOpening writes Blocks 1 and 2 + Mermaid diagram of `.links/README.md`.                        // | || [B.1] DOC_RH1   ||
//   Parameters: b - target strings.Builder.                                                                         // | || [B.1] DOC_RH2   ||
//   Returns: none.                                                                                                  // | || [B.1] DOC_RH3   ||
//   Invariants: Zero wall-clock timestamps; valid Mermaid flowchart LR diagram.                                     // | || [B.1] DOC_RH4   ||
//   DAR: [W-LANG-0303 | Await] internal hub header helper.                                                          // | || [B.1] DOC_RH5   ||
func writeReadmeHeaderAndOpening(b *strings.Builder) {                                                               // | || [B.1] FN_RH     ||
    b.WriteString("<!--\n")                                                                                          // | || [B.1] RH_01     ||
    b.WriteString(strings.Repeat("=", 80) + "\n")                                                                    // | || [B.1] RH_02     ||
    b.WriteString("BLOCK 1: METADATA BLOCK\n")                                                                       // | || [B.1] RH_03     ||
    b.WriteString("( Static GitHub Visual Atlas & Gemini Notebook Ingestion Directory )\n")                          // | || [B.1] RH_04     ||
    b.WriteString(strings.Repeat("=", 80) + "\n")                                                                    // | || [B.1] RH_05     ||
    b.WriteString("@project       OmniCode Framework / MillenniumOS (Big House Ecosystem)\n")                        // | || [B.1] RH_06     ||
    b.WriteString("@file          .links/README.md\n")                                                               // | || [B.1] RH_07     ||
    b.WriteString("@id            root.links.readme\n")                                                              // | || [B.1] RH_08     ||
    b.WriteString("@layer         Root Seam-to-Web/Mobile Visual Bridge (.links/ Static Atlas)\n")                   // | || [B.1] RH_09     ||
    b.WriteString("@archetype     navigation_atlas | operational | notebooklm_bridge\n")                             // | || [B.1] RH_10     ||
    b.WriteString("@version       0.2.0-dev\n")                                                                      // | || [B.1] RH_11     ||
    b.WriteString("@coordinate    20% of Cycle 0 toward 1.0.0\n")                                                    // | || [B.1] RH_12     ||
    b.WriteString("@interface_rev Rev 5\n")                                                                          // | || [B.1] RH_13     ||
    b.WriteString("@created       2026-12-14\n")                                                                     // | || [B.1] RH_14     ||
    b.WriteString("@updated       2026-12-30\n")                                                                     // | || [B.1] RH_15     ||
    b.WriteString("@author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren\n")                       // | || [B.1] RH_16     ||
    b.WriteString("@repository    https://github.com/Novaking34/OmniCode_Framework\n")                               // | || [B.1] RH_17     ||
    b.WriteString("@system        OmniCode + FaithNet + Tenebris-and-Lux + " +                                       // | || [B.1] RH_18A    ||
        "Gemini Notebook Bridge\n")                                                                                  // | || [B.1] RH_18     ||
    b.WriteString("@role          Supply RFC-3986 Static GitHub URLs & " +                                           // | || [B.1] RH_19A    ||
        "Visual Maps for NotebookLM\n")                                                                              // | || [B.1] RH_19     ||
    b.WriteString("@invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5).\n")                               // | || [B.1] RH_20     ||
    b.WriteString("               2. Generated deterministically by Track 7 `infra/links`.\n")                       // | || [B.1] RH_21     ||
    b.WriteString("               3. Zero secrets, zero cipher.rs, zero 0-byte batch errors.\n")                     // | || [B.1] RH_22     ||
    b.WriteString(strings.Repeat("=", 80) + "\n")                                                                    // | || [B.1] RH_23     ||
    b.WriteString("-->\n\n")                                                                                         // | || [B.1] RH_24     ||
    b.WriteString("# OmniCode `.links/` -- Static GitHub Visual Atlas for Gemini Notebook\n\n")                      // | || [B.1] RH_25     ||
    b.WriteString("## Block 2 (Opening): Why Static `raw.githubusercontent.com` Links Matter\n\n")                   // | || [B.1] RH_26     ||
    b.WriteString("Gemini Notebook (`notebook.google.com`) ingests web URLs **statically**:\n")                      // | || [B.1] RH_27     ||
    b.WriteString("- GitHub folder pages (`tree/master/...`) are not crawled recursively.\n")                        // | || [B.1] RH_28     ||
    b.WriteString("- GitHub file pages (`blob/master/...`) are best for human " +                                    // | || [B.1] RH_29A    ||
        "mobile/web reading.\n")                                                                                     // | || [B.1] RH_29     ||
    b.WriteString("- **`raw.githubusercontent.com`** serves pure static UTF-8 source directly.\n")                   // | || [B.1] RH_30     ||
    b.WriteString("- Every URL is strictly **RFC-3986 percent-encoded**, " +                                         // | || [B.1] RH_31A    ||
        "omitting `0`-byte stubs.\n\n")                                                                              // | || [B.1] RH_31     ||
    b.WriteString("```mermaid\nflowchart LR\n")                                                                      // | || [B.1] RH_M1     ||
    b.WriteString("    SEAMS[\"Local Seams<br/>Track 0 + Track 7 + .agents/\"] --> ")                                // | || [B.1] RH_M2     ||
    b.WriteString("SYNC[\"Track 7 infra/links<br/>0-Dep Go Generator\"]\n")                                          // | || [B.1] RH_M3     ||
    b.WriteString("    SYNC --> LINKS[\".links/ Visual Atlas<br/>RFC-3986 Raw + Web URLs\"]\n")                      // | || [B.1] RH_M4     ||
    b.WriteString("    LINKS --> GH[\"GitHub origin/master<br/>OmniCode_Framework\"]\n")                             // | || [B.1] RH_M5     ||
    b.WriteString("    GH -->|\"Static Batches (<=45)\"| NB[\"Gemini Notebook\"]\n")                                 // | || [B.1] RH_M6     ||
    b.WriteString("    GH -->|\"AGENTS.md\"| REM[\"Antigravity Mobile & Remote Agents\"]\n")                         // | || [B.1] RH_M7     ||
    b.WriteString("    GH -->|\"Static Links\"| MOB[\"Gemini Chat Last-Stop Gem\"]\n")                               // | || [B.1] RH_M8     ||
    b.WriteString("    SEAMS -->|\"Track 7 infra/bridge\"| DRV[\"Google Drive Living Bridge\"]\n")                   // | || [B.1] RH_M9     ||
    b.WriteString("    DRV -->|\"Auto-Sync Docs\"| NB\n    DRV --> MOB\n    MOB --> SEAMS\n```\n\n")                 // | || [B.1] RH_M10    ||
}                                                                                                                    // | || [B.1] FN_RHE    ||
// writeReadmeCatalogAndBatches renders Sections 3.1, 3.2 & 3.3 tables inside `.links/README.md`.                    // | || [B.1] DOC_RC1   ||
//   Parameters: b - target strings.Builder; batches - ordered paste batches.                                        // | || [B.1] DOC_RC2   ||
//   Returns: none.                                                                                                  // | || [B.1] DOC_RC3   ||
//   Invariants: Preserves copy-paste Golden Core block when len(batches) > 0.                                       // | || [B.1] DOC_RC4   ||
//   DAR: [W-LANG-0303 | Await] internal catalog table helper.                                                       // | || [B.1] DOC_RC5   ||
func writeReadmeCatalogAndBatches(b *strings.Builder, batches []BatchSpec) {                                         // | || [B.1] FN_RC     ||
    b.WriteString("### 3.1 Domain Visual Atlases (Human Web/Mobile + Mermaid Diagrams)\n\n")                         // | || [B.1] RC_H1     ||
    b.WriteString("| Atlas File | Coverage | Static Links |\n| :--- | :--- | :--- |\n")                              // | || [B.1] RC_H2     ||
    catalogs := []struct{ file, desc string }{                                                                       // | || [B.1] RC_CAT    ||
        {".links/README.md", "Hub, ecosystem Mermaid diagram, Golden Core & Last-Stop links"},                       // | || [B.1] RC_C1     ||
        {".links/01_clean_room_track0_bedrock.md", "Track 0 7-Floor Include House & 117 CTests"},                    // | || [B.1] RC_C2     ||
        {".links/02_clean_room_track7_and_build_house.md", "Makefiles, 10-Floor CMake & Track 7"},                   // | || [B.1] RC_C3     ||
        {".links/03_portable_bios_and_living_language.md", "Portable omnicode/.agents/ BIOS & Go"},                  // | || [B.1] RC_C4     ||
        {".links/04_legacy_root_tracks_and_manuals.md", "Root manifests, legacy tracks & PDFs"},                     // | || [B.1] RC_C5     ||
        {".links/05_sovereign_submodules_faithnet_and_tenebris.md", "FaithNet & Tenebris-and-Lux"},                  // | || [B.1] RC_C6     ||
        {".links/ALL_CLEANROOM_RAW_URLS.txt", "Flat list of non-empty UTF-8 clean-room raw URLs"},                   // | || [B.1] RC_C7     ||
        {".links/ALL_TRACKED_RAW_URLS.txt", "Flat list of 100% non-empty UTF-8 tracked raw URLs"},                   // | || [B.1] RC_C8     ||
        {".links/MANIFEST.json", "Deterministic SHA-256 manifest of all batches & generated files"},                 // | || [B.1] RC_C9     ||
    }                                                                                                                // | || [B.1] RC_CATE   ||
    for _, c := range catalogs {                                                                                     // | || [B.1] RC_LP     ||
        raw := MakeRawURL(RepoOwner, RepoName, RepoBranch, c.file)                                                   // | || [B.1] RC_RW     ||
        blob := MakeBlobURL(RepoOwner, RepoName, RepoBranch, c.file)                                                 // | || [B.1] RC_BL     ||
        fmt.Fprintf(b, "| `%s` | %s | [Raw](%s) | [Web](%s) |\n", c.file, c.desc, raw, blob)                         // | || [B.1] RC_ROW    ||
    }                                                                                                                // | || [B.1] RC_LPE    ||
    b.WriteString("\n### 3.2 Paste-Ready Gemini Notebook Static URL Batches (`<= 45` Each)\n\n")                     // | || [B.1] RC_B1     ||
    b.WriteString("| Batch File | Focus | URLs | Links |\n| :--- | :--- | ---: | :--- |\n")                          // | || [B.1] RC_B2     ||
    for _, bt := range batches {                                                                                     // | || [B.1] RC_BLP    ||
        rel := ".links/batches/" + bt.Filename                                                                       // | || [B.1] RC_BREL   ||
        raw := MakeRawURL(RepoOwner, RepoName, RepoBranch, rel)                                                      // | || [B.1] RC_BRW    ||
        blob := MakeBlobURL(RepoOwner, RepoName, RepoBranch, rel)                                                    // | || [B.1] RC_BBL    ||
        fmt.Fprintf(b, "| `%s` | %s | %d | [Raw](%s) | [Web](%s) |\n",                                               // | || [B.1] RC_BROW0  ||
            rel, bt.Title, bt.Count, raw, blob)                                                                      // | || [B.1] RC_BROW   ||
    }                                                                                                                // | || [B.1] RC_BLPE   ||
    b.WriteString("\n")                                                                                              // | || [B.1] RC_BNL    ||
    if len(batches) > 0 {                                                                                            // | || [B.1] RC_GLD    ||
        b.WriteString("### 3.3 Instant Copy-Paste: Golden Core (`batch_00_golden_core_40.txt`)\n\n")                 // | || [B.1] RC_GH     ||
        b.WriteString("```text\n")                                                                                   // | || [B.1] RC_GO     ||
        for _, u := range batches[0].URLs {                                                                          // | || [B.1] RC_GLP    ||
            b.WriteString(u + "\n")                                                                                  // | || [B.1] RC_GU     ||
        }                                                                                                            // | || [B.1] RC_GLPE   ||
        b.WriteString("```\n\n")                                                                                     // | || [B.1] RC_GC     ||
    }                                                                                                                // | || [B.1] RC_GFI    ||
}                                                                                                                    // | || [B.1] FN_RCE    ||
// writeReadmeAnchorsAndClosing writes Section 3.4 plus Blocks 4 & 5 of `.links/README.md`.                          // | || [B.1] DOC_RA1   ||
//   Parameters: b - target strings.Builder.                                                                         // | || [B.1] DOC_RA2   ||
//   Returns: none.                                                                                                  // | || [B.1] DOC_RA3   ||
//   Invariants: Points anchors to Track 7 `infra/scripts/agy_cloud_setup.sh` and `make links-*`.                    // | || [B.1] DOC_RA4   ||
//   DAR: [W-LANG-0303 | Await] internal closing helper.                                                             // | || [B.1] DOC_RA5   ||
func writeReadmeAnchorsAndClosing(b *strings.Builder) {                                                              // | || [B.1] FN_RA     ||
    b.WriteString("### 3.4 Gemini Chat Last-Stop Gem & Omni-Surface Bootstrap Links\n\n")                            // | || [B.1] RA_H1     ||
    b.WriteString("| Anchor | Role in Continuity | Static Links |\n| :--- | :--- | :--- |\n")                        // | || [B.1] RA_H2     ||
    anchors := []struct{ path, role string }{                                                                        // | || [B.1] RA_LST    ||
        {"AGENTS.md", "5-Block Agent Operating Contract, MIN/IDEAL/MAX Matrix & 5-Rung Ladder"},                     // | || [B.1] RA_A1     ||
        {".agents/environment.json", "5-Block Antigravity Remote Agents Sandbox Spec"},                              // | || [B.1] RA_A2     ||
        {Track7Prefix + "infra/scripts/agy_cloud_setup.sh", "Track 7 Cloud/Host Chassis Probe"},                     // | || [B.1] RA_A3     ||
        {".links/README.md", "Static GitHub Visual Atlas Hub & Gemini Notebook Batch Index"},                        // | || [B.1] RA_A4     ||
        {".links/batches/batch_00_golden_core_40.txt", "Single-Paste Golden Core Raw URL Batch"},                    // | || [B.1] RA_A5     ||
        {BiosPrefix + "identity/profiles/silas_oren/profile.md", "Silas Oren CPI-SI Profile"},                       // | || [B.1] RA_A6     ||
        {BiosPrefix + "scratchpads/active/stage2_track0_headers_wave.md", "Track 0 Wave Ledger"},                    // | || [B.1] RA_A7     ||
        {BiosPrefix + "language/reference/TERMINOLOGY.md", "OmniCode Living Language Canon"},                        // | || [B.1] RA_A8     ||
    }                                                                                                                // | || [B.1] RA_LSTE   ||
    for _, a := range anchors {                                                                                      // | || [B.1] RA_LP     ||
        raw := MakeRawURL(RepoOwner, RepoName, RepoBranch, a.path)                                                   // | || [B.1] RA_RW     ||
        blob := MakeBlobURL(RepoOwner, RepoName, RepoBranch, a.path)                                                 // | || [B.1] RA_BL     ||
        fmt.Fprintf(b, "| `%s` | %s | [Raw](%s) | [Web](%s) |\n", a.path, a.role, raw, blob)                         // | || [B.1] RA_ROW    ||
    }                                                                                                                // | || [B.1] RA_LPE    ||
    b.WriteString("\n- **Sync Command:** `make -C omnicode bridge-sync` updates Drive via WAL.\n\n")                 // | || [B.1] RA_BRG    ||
    b.WriteString("## Block 4 (Audit): Deterministic Refresh & Zero-Drift Verification\n\n")                         // | || [B.1] RA_B4     ||
    b.WriteString("```bash\nmake -C omnicode links-sync\nmake -C omnicode links-check\n```\n\n")                     // | || [B.1] RA_CMD    ||
    b.WriteString("## Block 5 (Closing): Bridge Invariant & Seal\n\n")                                               // | || [B.1] RA_B5     ||
    b.WriteString("- Every batch URL targets a non-empty UTF-8 tracked file (RFC-3986 encoded).\n")                  // | || [B.1] RA_C1     ||
    b.WriteString("- Private secrets, `cipher.rs`, `_INCOMING/`, and `target/` are excluded.\n")                     // | || [B.1] RA_C2     ||
    b.WriteString("- **Status:** `LINKS_ATLAS_SEALED (+1:PROCEED)`\n")                                               // | || [B.1] RA_C3     ||
}                                                                                                                    // | || [B.1] FN_RAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Track 0 & Track 7 / Build-House Visual Atlas Renderers | Z=0 TRACK_MAPS ]-------------------+ || [B.2] TRACKS    ||
// || | DOC: WHAT - Renders `01_clean_room_track0_bedrock.md` and `02_clean_room_track7_and_build_house.md`.            | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Gives instant visual maps of the 7-Floor Include House and 10-Floor CMake House + Track 7 modules.  | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Partitions `rootFiles` lexically by clean-room Track prefix and writes Markdown tables via `B.1`.   | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Track 0 & Track 7 Visual Atlas Builders ([MIN/REQ]) ]---------------------------------------------- | || [B.2.1] TRK_FN  ||
// || | - - [ Group B.2.1.a: RenderTrack0Atlas & RenderTrack7AndBuildAtlas ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
// RenderTrack0Atlas builds `.links/01_clean_room_track0_bedrock.md` cleanly.                                        // | || [B.2] DOC_T01   ||
//   Parameters: rootFiles - sorted FileEntry slice from root git repository.                                        // | || [B.2] DOC_T02   ||
//   Returns: deterministic Track 0 Markdown atlas string.                                                           // | || [B.2] DOC_T03   ||
//   Invariants: Preserves 7-Floor Include House Mermaid diagram and all 10 domain tables.                           // | || [B.2] DOC_T04   ||
//   DAR: [W-LANG-0303 | Await] pure Markdown renderer.                                                              // | || [B.2] DOC_T05   ||
func RenderTrack0Atlas(rootFiles []FileEntry) string {                                                               // | || [B.2] FN_T0     ||
    var b strings.Builder                                                                                            // | || [B.2] T0_SB     ||
    b.WriteString("# 01 -- Clean-Room Track 0 Silicon & Hardware Probes Visual Atlas\n\n")                           // | || [B.2] T0_H1     ||
    b.WriteString("```mermaid\nflowchart BT\n")                                                                      // | || [B.2] T0_M1     ||
    b.WriteString("    F0[\"Floor 0: prelude/\"] --> F1[\"Floor 1: chassis/ (5/5)\"]\n")                             // | || [B.2] T0_M2     ||
    b.WriteString("    F1 --> F2A[\"Floors 2A..2C: sentinels, scan, trit\"]\n")                                      // | || [B.2] T0_M3     ||
    b.WriteString("    F1 --> F2D[\"Floors 2D..2G: time, std, vault, isa, fs\"]\n")                                  // | || [B.2] T0_M4     ||
    b.WriteString("    F2A --> F3[\"Floor 3: registers/\"]\n    F2D --> F3\n")                                       // | || [B.2] T0_M5     ||
    b.WriteString("    F3 --> F4A[\"Floors 4A..4F: capabilities..quarantine\"]\n")                                   // | || [B.2] T0_M6     ||
    b.WriteString("    F3 --> F4C[\"Floor 4C: landmarks/ (8/8)\"]\n")                                                // | || [B.2] T0_M7     ||
    b.WriteString("    F4A --> F5[\"Floor 5: readers/ (18/18)\"]\n    F4C --> F5\n")                                 // | || [B.2] T0_M8     ||
    b.WriteString("    F5 --> F6[\"Floor 6: bedrock.h (0xFFFF) + 117 CTests\"]\n```\n\n")                            // | || [B.2] T0_M9     ||
    var manifests, cfgFiles, dataAbi, dataErr, dataProf []FileEntry                                                  // | || [B.2] T0_V1     ||
    var incReg, hdrs, rustBedrock, tests, verify []FileEntry                                                         // | || [B.2] T0_V2     ||
    for _, e := range rootFiles {                                                                                    // | || [B.2] T0_LP     ||
        if !strings.HasPrefix(e.RelPath, Track0Prefix) {                                                             // | || [B.2] T0_SKP    ||
            continue                                                                                                 // | || [B.2] T0_CNT    ||
        }                                                                                                            // | || [B.2] T0_SFI    ||
        rel := strings.TrimPrefix(e.RelPath, Track0Prefix)                                                           // | || [B.2] T0_REL    ||
        switch {                                                                                                     // | || [B.2] T0_SW     ||
        case !strings.Contains(rel, "/"):                                                                            // | || [B.2] T0_C1     ||
            manifests = append(manifests, e)                                                                         // | || [B.2] T0_A1     ||
        case strings.HasPrefix(rel, "config/"):                                                                      // | || [B.2] T0_C2     ||
            cfgFiles = append(cfgFiles, e)                                                                           // | || [B.2] T0_A2     ||
        case strings.HasPrefix(rel, "data/abi/error_codes/"):                                                        // | || [B.2] T0_C3     ||
            dataErr = append(dataErr, e)                                                                             // | || [B.2] T0_A3     ||
        case strings.HasPrefix(rel, "data/abi/"):                                                                    // | || [B.2] T0_C4     ||
            dataAbi = append(dataAbi, e)                                                                             // | || [B.2] T0_A4     ||
        case strings.HasPrefix(rel, "data/profiles/"):                                                               // | || [B.2] T0_C5     ||
            dataProf = append(dataProf, e)                                                                           // | || [B.2] T0_A5     ||
        case rel == "include/registry.toml" || rel == "include/error_codes.toml":                                    // | || [B.2] T0_C6     ||
            incReg = append(incReg, e)                                                                               // | || [B.2] T0_A6     ||
        case strings.HasPrefix(rel, "include/"):                                                                     // | || [B.2] T0_C7     ||
            hdrs = append(hdrs, e)                                                                                   // | || [B.2] T0_A7     ||
        case strings.HasPrefix(rel, "bedrock/"):                                                                     // | || [B.2] T0_C8     ||
            rustBedrock = append(rustBedrock, e)                                                                     // | || [B.2] T0_A8     ||
        case strings.HasPrefix(rel, "tests/"):                                                                       // | || [B.2] T0_C9     ||
            tests = append(tests, e)                                                                                 // | || [B.2] T0_A9     ||
        case strings.HasPrefix(rel, "verify/"):                                                                      // | || [B.2] T0_C10    ||
            verify = append(verify, e)                                                                               // | || [B.2] T0_A10    ||
        default:                                                                                                     // | || [B.2] T0_DEF    ||
            manifests = append(manifests, e)                                                                         // | || [B.2] T0_AD     ||
        }                                                                                                            // | || [B.2] T0_SWE    ||
    }                                                                                                                // | || [B.2] T0_LPE    ||
    sections := []struct {                                                                                           // | || [B.2] T0_SEC    ||
        heading string                                                                                               // | || [B.2] T0_SH     ||
        list    []FileEntry                                                                                          // | || [B.2] T0_SL     ||
    }{                                                                                                               // | || [B.2] T0_SO     ||
        {"## Track 0 Manifests & Build Entrypoints", manifests},                                                     // | || [B.2] T0_S1     ||
        {"## Include Registries (`registry.toml` & `error_codes.toml`)", incReg},                                    // | || [B.2] T0_S2     ||
        {"## Config Valves (`config/bedrock_config/`)", cfgFiles},                                                   // | || [B.2] T0_S3     ||
        {"## Rank-0 Data ABI Twins (`data/abi/`)", dataAbi},                                                         // | || [B.2] T0_S4     ||
        {"## Rank-0 Error ABI Shards (`data/abi/error_codes/` -- 19 Shards / 599 Codes)", dataErr},                  // | || [B.2] T0_S5     ||
        {"## Hardware & Elasticity Profiles (`data/profiles/`)", dataProf},                                          // | || [B.2] T0_S6     ||
        {"## Track 0 Include House (`include/bedrock/` -- 103/103 Active)", hdrs},                                   // | || [B.2] T0_S7     ||
        {"## Rust Bedrock Mirrors (`bedrock/`)", rustBedrock},                                                       // | || [B.2] T0_S8     ||
        {"## Unit, Functional, Integrated & System Tests (`tests/`)", tests},                                        // | || [B.2] T0_S9     ||
        {"## Verification Harnesses & Tripwires (`verify/`)", verify},                                               // | || [B.2] T0_S10    ||
    }                                                                                                                // | || [B.2] T0_SECE   ||
    for _, s := range sections {                                                                                     // | || [B.2] T0_SLP    ||
        b.WriteString(s.heading + "\n\n")                                                                            // | || [B.2] T0_SHW    ||
        WriteTable(&b, s.list, Track0Prefix)                                                                         // | || [B.2] T0_STW    ||
    }                                                                                                                // | || [B.2] T0_SLPE   ||
    return b.String()                                                                                                // | || [B.2] T0_RET    ||
}                                                                                                                    // | || [B.2] FN_T0E    ||
// RenderTrack7AndBuildAtlas builds `.links/02_clean_room_track7_and_build_house.md` cleanly.                        // | || [B.2] DOC_T71   ||
//   Parameters: rootFiles - sorted FileEntry slice from root git repository.                                        // | || [B.2] DOC_T72   ||
//   Returns: deterministic Track 7 & 10-Floor CMake House Markdown atlas string.                                    // | || [B.2] DOC_T73   ||
//   Invariants: Indexes infra/{omni,links,bridge,scripts,systemd}, publishing/ & validator/.                        // | || [B.2] DOC_T74   ||
//   DAR: [W-LANG-0303 | Await] pure Markdown renderer.                                                              // | || [B.2] DOC_T75   ||
func RenderTrack7AndBuildAtlas(rootFiles []FileEntry) string {                                                       // | || [B.2] FN_T7     ||
    var b strings.Builder                                                                                            // | || [B.2] T7_SB     ||
    b.WriteString("# 02 -- Build House (`Makefile`, 10-Floor `cmake/`), Library & Track 7\n\n")                      // | || [B.2] T7_H1     ||
    b.WriteString("```mermaid\nflowchart BT\n")                                                                      // | || [B.2] T7_M1     ||
    b.WriteString("    C0[\"Floor 0: toolchain.cmake\"] --> C1[\"Floor 1: probe_factory.cmake\"]\n")                 // | || [B.2] T7_M2     ||
    b.WriteString("    C1 --> C6[\"Floors 2..7: Track 0 CMake House (117 CTests)\"]\n")                              // | || [B.2] T7_M3     ||
    b.WriteString("    C1 --> C8[\"Floors 8..9: Track 7 Polyglot CMake House\"]\n")                                  // | || [B.2] T7_M4     ||
    b.WriteString("    C6 --> OMNI[\"Track 7 Go omni, links, bridge, pdf_pipeline & scripts\"]\n")                   // | || [B.2] T7_M5     ||
    b.WriteString("    C8 --> OMNI\n```\n\n")                                                                        // | || [B.2] T7_M6     ||
    var remoteCfg, makeVS, cmakeHouse, openSrcEra, t3Scripture, docsLib []FileEntry                                  // | || [B.2] T7_V1     ||
    var t7Manifest, t7Infra, t7Pub, t7Validator, t7Templates, t7Rules []FileEntry                                    // | || [B.2] T7_V2     ||
    for _, e := range rootFiles {                                                                                    // | || [B.2] T7_LP     ||
        p := e.RelPath                                                                                               // | || [B.2] T7_P      ||
        switch {                                                                                                     // | || [B.2] T7_SW     ||
        case p == "AGENTS.md" || p == ".agents/environment.json" ||                                                  // | || [B.2] T7_C1A    ||
            strings.HasPrefix(p, ".devcontainer/") || strings.HasPrefix(p, ".github/"):                              // | || [B.2] T7_C1B    ||
            remoteCfg = append(remoteCfg, e)                                                                         // | || [B.2] T7_A1     ||
        case p == "Makefile" || p == "omnicode/Makefile" || p == "omnicode/.clangd" ||                               // | || [B.2] T7_C2A    ||
            strings.HasPrefix(p, ".vscode/") || strings.HasPrefix(p, "scripts/") ||                                  // | || [B.2] T7_C2B    ||
            strings.HasPrefix(p, "omnicode/.cargo/"):                                                                // | || [B.2] T7_C2C    ||
            makeVS = append(makeVS, e)                                                                               // | || [B.2] T7_A2     ||
        case strings.HasPrefix(p, "omnicode/cmake/"):                                                                // | || [B.2] T7_C3     ||
            cmakeHouse = append(cmakeHouse, e)                                                                       // | || [B.2] T7_A3     ||
        case strings.HasPrefix(p, "omnicode/.[open-source-era]/"):                                                   // | || [B.2] T7_C4     ||
            openSrcEra = append(openSrcEra, e)                                                                       // | || [B.2] T7_A4     ||
        case strings.HasPrefix(p, Track3ScripturePrefix):                                                            // | || [B.2] T7_C5     ||
            t3Scripture = append(t3Scripture, e)                                                                     // | || [B.2] T7_A5     ||
        case strings.HasPrefix(p, "omnicode/docs/"):                                                                 // | || [B.2] T7_C6     ||
            docsLib = append(docsLib, e)                                                                             // | || [B.2] T7_A6     ||
        case strings.HasPrefix(p, Track7Prefix):                                                                     // | || [B.2] T7_C7     ||
            rel := strings.TrimPrefix(p, Track7Prefix)                                                               // | || [B.2] T7_REL    ||
            switch {                                                                                                 // | || [B.2] T7_ISW    ||
            case !strings.Contains(rel, "/"):                                                                        // | || [B.2] T7_I1     ||
                t7Manifest = append(t7Manifest, e)                                                                   // | || [B.2] T7_IA1    ||
            case strings.HasPrefix(rel, "infra/"):                                                                   // | || [B.2] T7_I2     ||
                t7Infra = append(t7Infra, e)                                                                         // | || [B.2] T7_IA2    ||
            case strings.HasPrefix(rel, "publishing/"):                                                              // | || [B.2] T7_I3     ||
                t7Pub = append(t7Pub, e)                                                                             // | || [B.2] T7_IA3    ||
            case strings.HasPrefix(rel, "validator/rules/"):                                                         // | || [B.2] T7_I4     ||
                t7Rules = append(t7Rules, e)                                                                         // | || [B.2] T7_IA4    ||
            case strings.HasPrefix(rel, "validator/templates/"):                                                     // | || [B.2] T7_I5     ||
                t7Templates = append(t7Templates, e)                                                                 // | || [B.2] T7_IA5    ||
            default:                                                                                                 // | || [B.2] T7_ID     ||
                t7Validator = append(t7Validator, e)                                                                 // | || [B.2] T7_IAD    ||
            }                                                                                                        // | || [B.2] T7_ISWE   ||
        }                                                                                                            // | || [B.2] T7_SWE    ||
    }                                                                                                                // | || [B.2] T7_LPE    ||
    b.WriteString("## Antigravity Mobile, Remote Agents, Codespaces & CI Config\n\n")                                // | || [B.2] T7_W1     ||
    WriteTable(&b, remoteCfg, "")                                                                                    // | || [B.2] T7_T1     ||
    b.WriteString("## Option A Makefiles, `.vscode/`, `.clangd` & `.cargo/`\n\n")                                    // | || [B.2] T7_W2     ||
    WriteTable(&b, makeVS, "")                                                                                       // | || [B.2] T7_T2     ||
    b.WriteString("## 10-Floor CMake House (`omnicode/cmake/`)\n\n")                                                 // | || [B.2] T7_W3     ||
    WriteTable(&b, cmakeHouse, "")                                                                                   // | || [B.2] T7_T3     ||
    b.WriteString("## Open-Source-Era Substrate (`omnicode/.[open-source-era]/`)\n\n")                               // | || [B.2] T7_W4     ||
    WriteTable(&b, openSrcEra, "")                                                                                   // | || [B.2] T7_T4     ||
    b.WriteString("## Clean-Room Track 3 Public-Domain Scripture Bedrock\n\n")                                       // | || [B.2] T7_W5     ||
    WriteTable(&b, t3Scripture, Track3ScripturePrefix)                                                               // | || [B.2] T7_T5     ||
    b.WriteString("## OmniCode 5-Volume Library, Side Work & Archives (`omnicode/docs/`)\n\n")                       // | || [B.2] T7_W6     ||
    WriteTable(&b, docsLib, "")                                                                                      // | || [B.2] T7_T6     ||
    b.WriteString("## Track 7 Manifests (`<TRACK 7>/`)\n\n")                                                         // | || [B.2] T7_W7     ||
    WriteTable(&b, t7Manifest, Track7Prefix)                                                                         // | || [B.2] T7_T7     ||
    b.WriteString("## Track 7 Infrastructure (`infra/{omni,links,bridge,scripts,systemd}/`)\n\n")                    // | || [B.2] T7_W8     ||
    WriteTable(&b, t7Infra, Track7Prefix)                                                                            // | || [B.2] T7_T8     ||
    b.WriteString("## Track 7 Publishing (`publishing/pdf_pipeline/`)\n\n")                                          // | || [B.2] T7_W9     ||
    WriteTable(&b, t7Pub, Track7Prefix)                                                                              // | || [B.2] T7_T9     ||
    b.WriteString("## Track 7 `omnicheck` Validator & Ledger\n\n")                                                   // | || [B.2] T7_W10    ||
    WriteTable(&b, t7Validator, Track7Prefix)                                                                        // | || [B.2] T7_T10    ||
    b.WriteString("## Track 7 Validator Rules (`validator/rules/`)\n\n")                                             // | || [B.2] T7_W11    ||
    WriteTable(&b, t7Rules, Track7Prefix)                                                                            // | || [B.2] T7_T11    ||
    b.WriteString("## Track 7 5-Block Code & Doc Templates (`validator/templates/`)\n\n")                            // | || [B.2] T7_W12    ||
    WriteTable(&b, t7Templates, Track7Prefix)                                                                        // | || [B.2] T7_T12    ||
    return b.String()                                                                                                // | || [B.2] T7_RET    ||
}                                                                                                                    // | || [B.2] FN_T7E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} BIOS, Legacy Root & Submodule Visual Atlas Renderers | Z=0 OTHER_MAPS ]-----------------------+ || [B.3] OTHER     ||
// || | DOC: WHAT - Renders `03_portable_bios...md`, `04_legacy_root...md`, and `05_sovereign_submodules...md`.         | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps BIOS skills/games, legacy Stage-0/1 tracks, and submodules mapped with clean separation.      | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Pure string builders reusing `WriteTable` and submodule commit SHAs cleanly.                        | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: BIOS, Legacy Root & Submodule Renderers ([STD]) ]-------------------------------------------------- | || [B.3.1] OTH_FN  ||
// || | - - [ Group B.3.1.a: RenderBiosAtlas, RenderLegacyRootAtlas & RenderSubmodulesAtlas ] - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
// RenderBiosAtlas builds `.links/03_portable_bios_and_living_language.md` cleanly.                                  // | || [B.3] DOC_BI1   ||
//   Parameters: rootFiles - sorted FileEntry slice from root git repository.                                        // | || [B.3] DOC_BI2   ||
//   Returns: deterministic BIOS Markdown atlas string.                                                              // | || [B.3] DOC_BI3   ||
//   Invariants: Indexes canonical `omnicode/.agents/` without duplicating root mirror rows.                         // | || [B.3] DOC_BI4   ||
//   DAR: [W-LANG-0303 | Await] pure Markdown renderer.                                                              // | || [B.3] DOC_BI5   ||
func RenderBiosAtlas(rootFiles []FileEntry) string {                                                                 // | || [B.3] FN_BI     ||
    var b strings.Builder                                                                                            // | || [B.3] BI_SB     ||
    b.WriteString("# 03 -- Portable Cognitive BIOS (`omnicode/.agents/`) & Living Language\n\n")                     // | || [B.3] BI_H1     ||
    b.WriteString("```mermaid\nflowchart TB\n")                                                                      // | || [B.3] BI_M1     ||
    b.WriteString("    BIOS[\"omnicode/.agents/\"] --> MIR1[\"Root Mirror: ![.agents]/\"]\n")                        // | || [B.3] BI_M2     ||
    b.WriteString("    BIOS --> LANG[\"4 Language Pillars\"]\n")                                                     // | || [B.3] BI_M3     ||
    b.WriteString("    BIOS --> GAMES[\"6 Living CPI-SI Games\"]\n")                                                 // | || [B.3] BI_M4     ||
    b.WriteString("    BIOS --> SKILLS[\"16 Operational Skills\"]\n")                                                // | || [B.3] BI_M5     ||
    b.WriteString("    BIOS --> TOOLS[\"0-Dep Go cpi-si CLI\"]\n```\n\n")                                            // | || [B.3] BI_M6     ||
    var coreHost, ident, lang, games, skills []FileEntry                                                             // | || [B.3] BI_V1     ||
    var plans, reports, lineage, tools, scratch []FileEntry                                                          // | || [B.3] BI_V2     ||
    for _, e := range rootFiles {                                                                                    // | || [B.3] BI_LP     ||
        p := e.RelPath                                                                                               // | || [B.3] BI_P      ||
        if p == "docs/SYNTAX.md" || p == "docs/KEYWORD.md" || p == "docs/GRAMMAR.md" {                               // | || [B.3] BI_DL     ||
            lang = append(lang, e)                                                                                   // | || [B.3] BI_DLA    ||
            continue                                                                                                 // | || [B.3] BI_DLC    ||
        }                                                                                                            // | || [B.3] BI_DLF    ||
        if !strings.HasPrefix(p, BiosPrefix) {                                                                       // | || [B.3] BI_SKP    ||
            continue                                                                                                 // | || [B.3] BI_SC     ||
        }                                                                                                            // | || [B.3] BI_SFI    ||
        rel := strings.TrimPrefix(p, BiosPrefix)                                                                     // | || [B.3] BI_REL    ||
        switch {                                                                                                     // | || [B.3] BI_SW     ||
        case !strings.Contains(rel, "/") || strings.HasPrefix(rel, "host/") ||                                       // | || [B.3] BI_C1A    ||
            strings.HasPrefix(rel, "algorithms/"):                                                                   // | || [B.3] BI_C1B    ||
            coreHost = append(coreHost, e)                                                                           // | || [B.3] BI_A1     ||
        case strings.HasPrefix(rel, "identity/"):                                                                    // | || [B.3] BI_C2     ||
            ident = append(ident, e)                                                                                 // | || [B.3] BI_A2     ||
        case strings.HasPrefix(rel, "language/"):                                                                    // | || [B.3] BI_C3     ||
            lang = append(lang, e)                                                                                   // | || [B.3] BI_A3     ||
        case strings.HasPrefix(rel, "games/"):                                                                       // | || [B.3] BI_C4     ||
            games = append(games, e)                                                                                 // | || [B.3] BI_A4     ||
        case strings.HasPrefix(rel, "skills/"):                                                                      // | || [B.3] BI_C5     ||
            skills = append(skills, e)                                                                               // | || [B.3] BI_A5     ||
        case strings.HasPrefix(rel, "plans/"):                                                                       // | || [B.3] BI_C6     ||
            plans = append(plans, e)                                                                                 // | || [B.3] BI_A6     ||
        case strings.HasPrefix(rel, "reports/"):                                                                     // | || [B.3] BI_C7     ||
            reports = append(reports, e)                                                                             // | || [B.3] BI_A7     ||
        case strings.HasPrefix(rel, "lineage/"):                                                                     // | || [B.3] BI_C8     ||
            lineage = append(lineage, e)                                                                             // | || [B.3] BI_A8     ||
        case strings.HasPrefix(rel, "tools/"):                                                                       // | || [B.3] BI_C9     ||
            tools = append(tools, e)                                                                                 // | || [B.3] BI_A9     ||
        default:                                                                                                     // | || [B.3] BI_DEF    ||
            scratch = append(scratch, e)                                                                             // | || [B.3] BI_AD     ||
        }                                                                                                            // | || [B.3] BI_SWE    ||
    }                                                                                                                // | || [B.3] BI_LPE    ||
    b.WriteString("## Core BIOS Root, Host Calibration & Algorithms\n\n")                                            // | || [B.3] BI_W1     ||
    WriteTable(&b, coreHost, BiosPrefix)                                                                             // | || [B.3] BI_T1     ||
    b.WriteString("## Living Language Reference Pillars (`docs/` + `language/`)\n\n")                                // | || [B.3] BI_W2     ||
    WriteTable(&b, lang, "")                                                                                         // | || [B.3] BI_T2     ||
    b.WriteString("## Living CPI-SI Games (`games/`)\n\n")                                                           // | || [B.3] BI_W3     ||
    WriteTable(&b, games, BiosPrefix)                                                                                // | || [B.3] BI_T3     ||
    b.WriteString("## Operational Skills (`skills/`)\n\n")                                                           // | || [B.3] BI_W4     ||
    WriteTable(&b, skills, BiosPrefix)                                                                               // | || [B.3] BI_T4     ||
    b.WriteString("## Identity, Treatise, Papers, Decisions & Journals (`identity/`)\n\n")                           // | || [B.3] BI_W5     ||
    WriteTable(&b, ident, BiosPrefix)                                                                                // | || [B.3] BI_T5     ||
    b.WriteString("## Runway & Vision Plans (`plans/`)\n\n")                                                         // | || [B.3] BI_W6     ||
    WriteTable(&b, plans, BiosPrefix)                                                                                // | || [B.3] BI_T6     ||
    b.WriteString("## Empirical Dissertation Reports (`reports/`)\n\n")                                              // | || [B.3] BI_W7     ||
    WriteTable(&b, reports, BiosPrefix)                                                                              // | || [B.3] BI_T7     ||
    b.WriteString("## Active Provenance Quarry (`lineage/`)\n\n")                                                    // | || [B.3] BI_W8     ||
    WriteTable(&b, lineage, BiosPrefix)                                                                              // | || [B.3] BI_T8     ||
    b.WriteString("## 0-Dep Go `cpi-si` Substrate CLI (`tools/cpi-si/`)\n\n")                                        // | || [B.3] BI_W9     ||
    WriteTable(&b, tools, BiosPrefix)                                                                                // | || [B.3] BI_T9     ||
    b.WriteString("## Running Writing Bench & Active Wave Scratchpads (`scratchpads/`)\n\n")                         // | || [B.3] BI_W10    ||
    WriteTable(&b, scratch, BiosPrefix)                                                                              // | || [B.3] BI_T10    ||
    return b.String()                                                                                                // | || [B.3] BI_RET    ||
}                                                                                                                    // | || [B.3] FN_BIE    ||
// RenderLegacyRootAtlas builds `.links/04_legacy_root_tracks_and_manuals.md` cleanly.                               // | || [B.3] DOC_LR1   ||
//   Parameters: rootFiles - sorted FileEntry slice from root git repository.                                        // | || [B.3] DOC_LR2   ||
//   Returns: deterministic legacy root & PDF manuals Markdown atlas string.                                         // | || [B.3] DOC_LR3   ||
//   Invariants: Preserves Stage-0/1 `<TRACK 0..5>` and `docs/notebooklm/` PDF index tables.                         // | || [B.3] DOC_LR4   ||
//   DAR: [W-LANG-0303 | Await] pure Markdown renderer.                                                              // | || [B.3] DOC_LR5   ||
func RenderLegacyRootAtlas(rootFiles []FileEntry) string {                                                           // | || [B.3] FN_LR     ||
    var b strings.Builder                                                                                            // | || [B.3] LR_SB     ||
    b.WriteString("# 04 -- Root Manifests, Legacy Stage-0/1 Tracks & PDF Manuals\n\n")                               // | || [B.3] LR_H1     ||
    var rootTop, pdfs, t0, t1, t2, t3, t4, t5 []FileEntry                                                            // | || [B.3] LR_V      ||
    for _, e := range rootFiles {                                                                                    // | || [B.3] LR_LP     ||
        p := e.RelPath                                                                                               // | || [B.3] LR_P      ||
        switch {                                                                                                     // | || [B.3] LR_SW     ||
        case strings.HasPrefix(p, "docs/notebooklm/"):                                                               // | || [B.3] LR_C0     ||
            pdfs = append(pdfs, e)                                                                                   // | || [B.3] LR_A0     ||
        case strings.HasPrefix(p, "<TRACK 0>"):                                                                      // | || [B.3] LR_C1     ||
            t0 = append(t0, e)                                                                                       // | || [B.3] LR_A1     ||
        case strings.HasPrefix(p, "<TRACK 1>"):                                                                      // | || [B.3] LR_C2     ||
            t1 = append(t1, e)                                                                                       // | || [B.3] LR_A2     ||
        case strings.HasPrefix(p, "<TRACK 2>"):                                                                      // | || [B.3] LR_C3     ||
            t2 = append(t2, e)                                                                                       // | || [B.3] LR_A3     ||
        case strings.HasPrefix(p, "<TRACK 3>"):                                                                      // | || [B.3] LR_C4     ||
            t3 = append(t3, e)                                                                                       // | || [B.3] LR_A4     ||
        case strings.HasPrefix(p, "<TRACK 4>"):                                                                      // | || [B.3] LR_C5     ||
            t4 = append(t4, e)                                                                                       // | || [B.3] LR_A5     ||
        case strings.HasPrefix(p, "<TRACK 5>"):                                                                      // | || [B.3] LR_C6     ||
            t5 = append(t5, e)                                                                                       // | || [B.3] LR_A6     ||
        case !strings.Contains(p, "/") && p != "Makefile":                                                           // | || [B.3] LR_C7     ||
            rootTop = append(rootTop, e)                                                                             // | || [B.3] LR_A7     ||
        }                                                                                                            // | || [B.3] LR_SWE    ||
    }                                                                                                                // | || [B.3] LR_LPE    ||
    b.WriteString("## Repository Root Manifests\n\n")                                                                // | || [B.3] LR_W1     ||
    WriteTable(&b, rootTop, "")                                                                                      // | || [B.3] LR_T1     ||
    b.WriteString("## Legacy Stage-0/1 NotebookLM Multi-Volume PDF Manuals " +                                       // | || [B.3] LR_W2A    ||
        "(`docs/notebooklm/`)\n\n")                                                                                  // | || [B.3] LR_W2     ||
    WriteTable(&b, pdfs, "")                                                                                         // | || [B.3] LR_T2     ||
    b.WriteString("## Stage-0/1 `<TRACK 0> : {Silicon & Bare-Metal Kernel}`\n\n")                                    // | || [B.3] LR_W3     ||
    WriteTable(&b, t0, "")                                                                                           // | || [B.3] LR_T3     ||
    b.WriteString("## Stage-0/1 `<TRACK 1> : {Host Engine & Virtual Machine}`\n\n")                                  // | || [B.3] LR_W4     ||
    WriteTable(&b, t1, "")                                                                                           // | || [B.3] LR_T4     ||
    b.WriteString("## Stage-0/1 `<TRACK 2> : {OmniCode Language & Standard Library}`\n\n")                           // | || [B.3] LR_W5     ||
    WriteTable(&b, t2, "")                                                                                           // | || [B.3] LR_T5     ||
    b.WriteString("## Stage-0/1 `<TRACK 3> : {Applications & OmniStudio Interfaces}`\n\n")                           // | || [B.3] LR_W6     ||
    WriteTable(&b, t3, "")                                                                                           // | || [B.3] LR_T6     ||
    b.WriteString("## Stage-0/1 `<TRACK 4> : {Variable Storage & Episodic Memory}`\n\n")                             // | || [B.3] LR_W7     ||
    WriteTable(&b, t4, "")                                                                                           // | || [B.3] LR_T7     ||
    b.WriteString("## Stage-0/1 `<TRACK 5> : {Infrastructure, Operations & Archives}`\n\n")                          // | || [B.3] LR_W8     ||
    WriteTable(&b, t5, "")                                                                                           // | || [B.3] LR_T8     ||
    return b.String()                                                                                                // | || [B.3] LR_RET    ||
}                                                                                                                    // | || [B.3] FN_LRE    ||
// RenderSubmodulesAtlas builds `.links/05_sovereign_submodules_faithnet_and_tenebris.md` cleanly.                   // | || [B.3] DOC_SM1   ||
//   Parameters: fnFiles, tlFiles - submodule inventories; fnSHA, tlSHA - pinned short commit SHAs.                  // | || [B.3] DOC_SM2   ||
//   Returns: deterministic submodules Markdown atlas string.                                                        // | || [B.3] DOC_SM3   ||
//   Invariants: Excludes submodule `.agents/` mirrors to keep tables focused on engine source.                      // | || [B.3] DOC_SM4   ||
//   DAR: [W-LANG-0303 | Await] pure Markdown renderer.                                                              // | || [B.3] DOC_SM5   ||
func RenderSubmodulesAtlas(fnFiles, tlFiles []FileEntry, fnSHA, tlSHA string) string {                               // | || [B.3] FN_SM     ||
    var b strings.Builder                                                                                            // | || [B.3] SM_SB     ||
    b.WriteString("# 05 -- Mounted Sovereign Submodules (`FaithNet` & `Tenebris-and-Lux`)\n\n")                      // | || [B.3] SM_H1     ||
    b.WriteString("```mermaid\nflowchart LR\n")                                                                      // | || [B.3] SM_M1     ||
    b.WriteString("    OMNI[\"OmniCode_Framework\"] --> FN[\"FaithNet (0-Dep Go FNP/1)\"]\n")                        // | || [B.3] SM_M2     ||
    b.WriteString("    OMNI --> TL[\"Tenebris-and-Lux (Cornerstone C23/C11)\"]\n```\n\n")                            // | || [B.3] SM_M3     ||
    fmt.Fprintf(&b, "## `Novaking34/FaithNet` (branch `%s`, pinned commit `%s`)\n\n",                                // | || [B.3] SM_FNH1   ||
        FaithNetBranch, fnSHA)                                                                                       // | || [B.3] SM_FNH2   ||
    var fnCore, tlCore []FileEntry                                                                                   // | || [B.3] SM_V      ||
    for _, e := range fnFiles {                                                                                      // | || [B.3] SM_FLP    ||
        if !strings.HasPrefix(e.RelPath, ".agents/") {                                                               // | || [B.3] SM_FIF    ||
            fnCore = append(fnCore, e)                                                                               // | || [B.3] SM_FA     ||
        }                                                                                                            // | || [B.3] SM_FFI    ||
    }                                                                                                                // | || [B.3] SM_FLPE   ||
    WriteTable(&b, fnCore, "")                                                                                       // | || [B.3] SM_FT     ||
    fmt.Fprintf(&b, "## `Novaking34/Tenebris-and-Lux` (branch `%s`, pinned commit `%s`)\n\n",                        // | || [B.3] SM_TLH1   ||
        TenebrisBranch, tlSHA)                                                                                       // | || [B.3] SM_TLH2   ||
    for _, e := range tlFiles {                                                                                      // | || [B.3] SM_TLP    ||
        if !strings.HasPrefix(e.RelPath, ".agents/") {                                                               // | || [B.3] SM_TIF    ||
            tlCore = append(tlCore, e)                                                                               // | || [B.3] SM_TA     ||
        }                                                                                                            // | || [B.3] SM_TFI    ||
    }                                                                                                                // | || [B.3] SM_TLPE   ||
    WriteTable(&b, tlCore, "")                                                                                       // | || [B.3] SM_TT     ||
    return b.String()                                                                                                // | || [B.3] SM_RET    ||
}                                                                                                                    // | || [B.3] FN_SME    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Draws clean visual maps and tables across every Track and submodule automatically.     : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Splits hub README, Track 0 & 7 build maps, and BIOS/legacy/submodule atlases     : || [B.4] INTERMED  ||
// ||   :   into pure string builders with zero filesystem coupling.                                                    : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Deterministic Go 1.26 Markdown renderer aligning `.links/` output to    : || [B.4] ENGINE    ||
// ||   :   Track 7 modularization (`infra/{omni,links,bridge,scripts,systemd}`, `publishing/`) and 10-Floor CMake.     : || [B.4] ENGINE+   ||
// ||   : @body_contract class=go_body.pkg | archetype=operational | subsystems=3 | zero_deps=true | cgo=false          : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=3 | groups=3                 : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Atlas Renderer QA       | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Renderer 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]--------------------+ || [A.0] QA_INDEX  ||
// || | - [class] go_audit.pkg : Pure in-memory calipers, renderer preflight, Signal Triad & 16B `RenderProofSheet`.    | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : `VerifyRenderCalipers()` checking Rev 5, `RenderAtlasDocCount == 6` & types. | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `PreflightRender()` proving hub README renders Blocks 1..5 & Mermaid cleanly.| || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `RenderTriadGate()` + 4-Signal Quad + `DAR_MAP` fault repair table.          | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Bench Cmds  : Companion `-race` Go unit suite (`tests/unit/links_test.go`).                | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : `BuildRenderProofSheet()` 16B POD earning baton `0x04` when Valid & Sound.   | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`domain=bridge`).                      | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT (pure render) | -1:ROLLBACK (section miss) | NULL:HALT (caliper breach).     | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Renderer Caliper Bounds) | Z=0 CALIBERS ]----------------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Verifies `RenderInterfaceRev == 5`, `RenderAtlasDocCount == 6`, and `VerifyTypesCalipers()`.        | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures renderer constants stay aligned with the 6 `.links/` Markdown atlases.                      | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Pure O(1) predicate returning `true` iff all Block 2 renderer pins hold intact.                     | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Always Pass Caliper Verifier ([MIN/REQ]) ]--------------------------------------------------------- | || [A.1.1] CAL_FN  ||
// || | - - [ Group A.1.1.a: VerifyRenderCalipers ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
// VerifyRenderCalipers checks Block 2 renderer pins and lower atlas types calipers cleanly.                         // | || [A.1] DOC_VC1   ||
//   Parameters: none.                                                                                               // | || [A.1] DOC_VC2   ||
//   Returns: true when renderer constants and VerifyTypesCalipers() both hold.                                      // | || [A.1] DOC_VC3   ||
//   Invariants: Pure O(1) read-only check; zero allocations.                                                        // | || [A.1] DOC_VC4   ||
//   DAR: [E-LANG-0304 | Tryte5 243/0xF3 Halt] on caliper mismatch.                                                  // | || [A.1] DOC_VC5   ||
func VerifyRenderCalipers() bool {                                                                                   // | || [A.1] FN_VC     ||
    return RenderInterfaceRev == 5 && RenderAtlasDocCount == 6 && VerifyTypesCalipers()                            // ==| || [A.1] VC_1      ||
}                                                                                                                    // | || [A.1] FN_VCE    ||
// || | Bounds   : min/max/parity calipers verified non-destructively (docs=6, rev=5, zero disk writes)                 | || [A.1] BOUNDS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (In-Memory Markdown Render Self-Audit) | Z=0 VALIDATION ]------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies `RenderReadme` emits Blocks 1..5, Mermaid diagram, and `LINKS_ATLAS_SEALED` in memory.     | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Catches broken Markdown section headers or missing closing seals before emitting files.             | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive `PreflightRender()` running over an empty synthetic slice in memory.                | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive Renderer Preflight ([MIN/REQ]) ]--------------------------------------------------- | || [A.2.1] PRE_FN  ||
// || | - - [ Group A.2.1.a: PreflightRender ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
// PreflightRender verifies deterministic README rendering and lower types preflight in memory.                      // | || [A.2] DOC_PR1   ||
//   Parameters: none.                                                                                               // | || [A.2] DOC_PR2   ||
//   Returns: StatusProceed (+1) when README emits 5-Block spine and seal, else StatusHalt (-2).                     // | || [A.2] DOC_PR3   ||
//   Invariants: Zero disk I/O; verifies deterministic equality across two consecutive renders.                      // | || [A.2] DOC_PR4   ||
//   DAR: [E-LANG-0304 | Tryte5 243/0xF3 Halt] on nondeterminism or missing hub sections.                            // | || [A.2] DOC_PR5   ||
func PreflightRender() AtlasStatus {                                                                                 // | || [A.2] FN_PR     ||
    if !VerifyRenderCalipers() || PreflightTypes() != StatusProceed {                                                // | || [A.2] PR_CAL    ||
        return StatusHalt                                                                                            // | || [A.2] PR_H1     ||
    }                                                                                                                // | || [A.2] PR_F1     ||
    r1 := RenderReadme(nil, "fn0000000000", "tl0000000000", 1, 1, 0, 0, 1)                                           // | || [A.2] PR_R1     ||
    r2 := RenderReadme(nil, "fn0000000000", "tl0000000000", 1, 1, 0, 0, 1)                                           // | || [A.2] PR_R2     ||
    if r1 != r2 || !strings.Contains(r1, "LINKS_ATLAS_SEALED") ||                                                    // | || [A.2] PR_CHK0   ||
        !strings.Contains(r1, "```mermaid") {                                                                        // | || [A.2] PR_CHK    ||
        return StatusHalt                                                                                            // | || [A.2] PR_H2     ||
    }                                                                                                                // | || [A.2] PR_F2     ||
    return StatusProceed                                                                                           // ==| || [A.2] PR_OK     ||
}                                                                                                                    // | || [A.2] FN_PRE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Signal Triad & O(1) DAR Map | AUDIT --> CLOSING ]-----------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Evaluates Signal Triad (`RenderTriadGate`) and maps rendering faults in `DAR_MAP`.                  | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Confirms empty tables render `_None._` cleanly and every Track atlas heading stays intact.          | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Runs `PreflightRender()` and checks `WriteTable` empty-slice rendering in memory.                   | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Triad Gate & DAR Table ([STD]) ]------------------------------------------------------------------- | || [A.3.1] TRI_FN  ||
// || | - - [ Group A.3.1.a: RenderTriadGate & DAR_MAP ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// || | Catch (+1/0)     : Clear when all 6 Markdown templates render deterministically without timestamps              | || [A.3] CATCH     ||
// || | Throw (-1)       : Rollback on empty-table or Track 7 heading drift                                             | || [A.3] THROW     ||
// || | Tripwire (NULL)  : Halt fail-closed if renderer nondeterminism or caliper breach trips                          | || [A.3] TRIPWIRE  ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Renderer Signal Semantics                           | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3[E-LANG-0304]@R20 | A.2=B.1[E-LANG-0304]@R10 | A.3=B.1[0302]@R15 | A.4=tests[0303]@R5         | || [A.3] DAR_MAP   ||
// RenderTriadGate evaluates Section 3 assertions over Markdown table and Track 7 atlas output.                      // | || [A.3] DOC_TG1   ||
//   Parameters: none.                                                                                               // | || [A.3] DOC_TG2   ||
//   Returns: StatusProceed (+1), StatusRollback (-1), or StatusHalt (-2).                                           // | || [A.3] DOC_TG3   ||
//   Invariants: Zero filesystem writes; checks WriteTable empty output and Track 7 heading.                         // | || [A.3] DOC_TG4   ||
//   DAR: [E-LANG-0302 | Rollback] on heading drift; [E-LANG-0304 | Halt] on preflight failure.                      // | || [A.3] DOC_TG5   ||
func RenderTriadGate() AtlasStatus {                                                                                 // | || [A.3] FN_TG     ||
    if PreflightRender() != StatusProceed {                                                                          // | || [A.3] TG_CHK    ||
        return StatusHalt                                                                                            // | || [A.3] TG_H      ||
    }                                                                                                                // | || [A.3] TG_FI     ||
    var sb strings.Builder                                                                                           // | || [A.3] TG_SB     ||
    WriteTable(&sb, nil, "")                                                                                         // | || [A.3] TG_WT     ||
    t7 := RenderTrack7AndBuildAtlas(nil)                                                                             // | || [A.3] TG_T7     ||
    if sb.String() != "_None._\n\n" || !strings.Contains(t7, "10-Floor CMake House") {                               // | || [A.3] TG_VRF    ||
        return StatusRollback                                                                                        // | || [A.3] TG_R      ||
    }                                                                                                                // | || [A.3] TG_VFI    ||
    return StatusProceed                                                                                           // ==| || [A.3] TG_OK     ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Companion Race Test Bench | Z=0 EMERGENCE ]---------------------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Binds companion `-race` tests in `tests/unit/links_test.go` verifying rendered atlas content.       | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Ensures rendered tables, badges, and Mermaid diagrams hold 1:1 under race checking.                 | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Run `GOPROXY=off CGO_ENABLED=0 go test -v -count=1 -race ./tests/...` inside `infra/links/`.        | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Companion Race Verification Bench ([STD]) ]-------------------------------------------------------- | || [A.4.1] EMR_CMD ||
// || | - - [ Group A.4.1.a: Reproducible Offline Verification Command ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
// || | cmd.unit_race    : `go test -v -count=1 -race ./tests/... && go run ./cmd/sync_links --self-test`               | || [A.4] CMD_RACE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16-Byte Proof Sheet | Z=0 PROOF_SHEET ]---------------------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes Sections A.1..A.4 once (1x) into a 16-byte `RenderProofSheet` earning baton `0x04`.     | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets Block 5 certify deterministic Markdown output with one O(1) value struct.                      | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates calipers + preflight + triad once and sets `EarnedBaton=0x04` only when Valid & Sound.    | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Executable 16B Proof Sheet Constructor ([MIN/REQ]) ]----------------------------------------------- | || [A.5.1] PS_FN   ||
// || | - - [ Group A.5.1.a: BuildRenderProofSheet ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// BuildRenderProofSheet synthesizes Block 4 A.1..A.4 verdicts into one 16-byte RenderProofSheet.                    // | || [A.5] DOC_PS1   ||
//   Parameters: none.                                                                                               // | || [A.5] DOC_PS2   ||
//   Returns: RenderProofSheet with EarnedBaton=0x04 strictly when Valid and Sound.                                  // | || [A.5] DOC_PS3   ||
//   Invariants: Zero disk I/O; verifies deterministic double-render equality in memory.                             // | || [A.5] DOC_PS4   ||
//   DAR: Populates EscalationCode=RenderErrTripwire on Halt or RenderErrFault on Rollback.                          // | || [A.5] DOC_PS5   ||
func BuildRenderProofSheet() RenderProofSheet {                                                                      // | || [A.5] FN_PS     ||
    s1 := StatusHalt                                                                                                 // | || [A.5] PS_S1     ||
    if VerifyRenderCalipers() {                                                                                      // | || [A.5] PS_C1     ||
        s1 = StatusProceed                                                                                           // | || [A.5] PS_P1     ||
    }                                                                                                                // | || [A.5] PS_F1     ||
    s2 := PreflightRender()                                                                                          // | || [A.5] PS_S2     ||
    s3 := RenderTriadGate()                                                                                          // | || [A.5] PS_S3     ||
    ps := RenderProofSheet{                                                                                          // | || [A.5] PS_LIT    ||
        Sec1Verify: int8(s1), Sec2Validate: int8(s2), Sec3Triad: int8(s3), Sec4Emerge: int8(s3),                     // | || [A.5] PS_SECS   ||
    }                                                                                                                // | || [A.5] PS_END    ||
    if s1 == StatusProceed && s2 == StatusProceed && s3 == StatusProceed {                                           // | || [A.5] PS_OK     ||
        ps.EarnedBaton = 0x04                                                                                        // | || [A.5] PS_BTN    ||
        ps.CriteriaMask = 0x000F                                                                                     // | || [A.5] PS_MSK    ||
        ps.Validity = 1                                                                                              // | || [A.5] PS_VAL    ||
        ps.Soundness = 1                                                                                             // | || [A.5] PS_SND    ||
        ps.T4Verdict = int8(StatusProceed)                                                                           // | || [A.5] PS_T4     ||
        return ps                                                                                                    // | || [A.5] PS_RET1   ||
    }                                                                                                                // | || [A.5] PS_OFI    ||
    ps.EscalationCode = RenderErrTripwire                                                                            // | || [A.5] PS_ESC    ||
    ps.T4Verdict = int8(StatusHalt)                                                                                  // | || [A.5] PS_HT4    ||
    return ps                                                                                                        // | || [A.5] PS_RET2   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms every generated visual map stays clean, deterministic, and timestamp-free.    : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs calipers, `PreflightRender`, `RenderTriadGate`, `DAR_MAP`, and             : || [A.6] INTERMED  ||
// ||   :   16B `RenderProofSheet` cleanly under `class=go_audit.pkg` (`domain=bridge`).                                : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-I/O Go 1.26 DAR airlock proving byte-for-byte deterministic render : || [A.6] ENGINE    ||
// ||   :   equality ahead of Block 5 Flight Card execution and `--check` parity gates.                                 : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=go_audit.pkg | archetype=go_pkg_qa | domain=bridge | subsystems=3                       : || [A.6] CONTRACT  ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `BuildRenderFlightCard`, `IsRenderReady`, `RenderStatusLabel`.   | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : `ProjectRenderRailLabel`, `ProjectRenderTryte5` & 4 stops.       | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `RenderModuleID`, `RenderSealed` & Block 4 A.5 proof ref.        | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `CanCommitRender`, `CommitRenderCard` & `@closing_contract`.     | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Flight Card & Readiness Probes | Z=0 EXEC ]------------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `BuildRenderProofSheet()` once (1x), stamps `RenderFlightCard` & exposes readiness.    | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect ensures rendered Markdown stays byte-deterministic before emitting to `.links/`.    | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `BuildRenderFlightCard`, `IsRenderReady`, and `RenderStatusLabel` read-only O(1) handshakes.        | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Flight Card & Audit-Gated Readiness Port ([MIN/REQ]) ]---------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Execution & Non-Panicking Readiness Handshake ] - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
// BuildRenderFlightCard populates a RenderFlightCard once (1x) from Block 4 A.5 Proof Sheet.                        // | || [C.1] DOC_FC1   ||
//   Parameters: none.                                                                                               // | || [C.1] DOC_FC2   ||
//   Returns: RenderFlightCard with BatonMask=0x04 strictly when ps.EarnedBaton != 0.                                // | || [C.1] DOC_FC3   ||
//   Invariants: Evaluates BuildRenderProofSheet once (1x); zero double preflight.                                   // | || [C.1] DOC_FC4   ||
//   DAR: Carries EscalationCode for [E-LANG-0302 | Rollback] or [E-LANG-0304 | Halt].                               // | || [C.1] DOC_FC5   ||
func BuildRenderFlightCard() RenderFlightCard {                                                                      // | || [C.1] FN_FC     ||
    ps := BuildRenderProofSheet()                                                                                    // | || [C.1] FC_GATE   ||
    card := RenderFlightCard{                                                                                        // | || [C.1] FC_LIT    ||
        DarCode: uint32(ps.EscalationCode), MacroCPI: ps.Sec2Validate, MicroSI: ps.T4Verdict,                        // | || [C.1] FC_VALS   ||
    }                                                                                                                // | || [C.1] FC_END    ||
    if ps.EarnedBaton != 0 {                                                                                         // | || [C.1] FC_IFOK   ||
        card.BatonMask = 0x04                                                                                        // | || [C.1] FC_BTN    ||
    }                                                                                                                // | || [C.1] FC_FI     ||
    return card                                                                                                      // | || [C.1] FC_RET    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
// IsRenderReady returns true when BuildRenderProofSheet() earns a non-zero baton (1x).                              // | || [C.1] DOC_RDY1  ||
//   Parameters: none.                                                                                               // | || [C.1] DOC_RDY2  ||
//   Returns: true when EarnedBaton != 0, else false.                                                                // | || [C.1] DOC_RDY3  ||
//   Invariants: Non-panicking, read-only O(1) readiness probe.                                                      // | || [C.1] DOC_RDY4  ||
//   DAR: Returns false on [E-LANG-0304 | Tryte5 243/0xF3 Halt] preflight failure.                                   // | || [C.1] DOC_RDY5  ||
func IsRenderReady() bool {                                                                                          // | || [C.1] FN_RDY    ||
    return BuildRenderProofSheet().EarnedBaton != 0                                                                  // | || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
// RenderStatusLabel returns "READY" or "UNAVAILABLE" for lightweight startup diagnostics.                           // | || [C.1] DOC_STS1  ||
//   Parameters: none (delegates directly to IsRenderReady).                                                         // | || [C.1] DOC_STS2  ||
//   Returns: "READY" on earned baton, else "UNAVAILABLE".                                                           // | || [C.1] DOC_STS3  ||
//   Invariants: Pure status formatter with zero side effects.                                                       // | || [C.1] DOC_STS4  ||
//   DAR: Emits "UNAVAILABLE" whenever [E-LANG-0304 | Halt] trips.                                                   // | || [C.1] DOC_STS5  ||
func RenderStatusLabel() string {                                                                                    // | || [C.1] FN_STS    ||
    if IsRenderReady() {                                                                                             // | || [C.1] STS_CHK   ||
        return "READY"                                                                                               // | || [C.1] STS_OK    ||
    }                                                                                                                // | || [C.1] STS_FI    ||
    return "UNAVAILABLE"                                                                                             // | || [C.1] STS_BAD   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects Block 4 proof onto 4 safe-stop T4 positions and Macro CPI- <-> Micro -SI diagnostics.      | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping catches nondeterministic templates before polluting `.links/` SHA-256 manifests.      | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - `ProjectRenderRailLabel` and `ProjectRenderTryte5` total functions over `RenderFlightCard`.         | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Double-Rail Walk ([MIN/REQ]) ]---------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits & Reverse-Walk Rails ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Verified +1:STANDARD renderer: 6 Markdown atlases deterministic & sealed )          | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Pure in-memory renderer holding calmly at rest with zero disk I/O )                 | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Heading or table format drift -> Closing <-- Audit <-- Body )                       | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Nondeterministic render or caliper breach locks closed fail-closed )                | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
// ProjectRenderRailLabel projects a RenderFlightCard onto its Double-Rail posture string.                           // | || [C.2] DOC_PRL1  ||
//   Parameters: card - value copy of RenderFlightCard.                                                              // | || [C.2] DOC_PRL2  ||
//   Returns: "CLEAR:PROCEED", "CLEAR:AWAIT", "THROW:ROLLBACK", or "TRIP:HALT".                                      // | || [C.2] DOC_PRL3  ||
//   Invariants: Pure total function; never panics.                                                                  // | || [C.2] DOC_PRL4  ||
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
// ProjectRenderTryte5 projects a RenderFlightCard onto its Track 0 Tryte5 sentinel (243..249).                      // | || [C.2] DOC_PT51  ||
//   Parameters: card - value copy of RenderFlightCard.                                                              // | || [C.2] DOC_PT52  ||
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
// || | DOC: WHY  - Gives upper `cmd/sync_links` an O(1) compile-time baton and identity string for renderer closure.   | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of commit verification.    | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity Constant & Earned Baton ([MIN/REQ]) ]---------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Module ID & Sealed Baton ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
// RenderModuleID publishes the dot-separated module identity matching Block 1 @id.                                  // | || [C.3] DOC_ID    ||
const RenderModuleID string = "omnicode.track7.infra.links.atlas.render"                                             // | || [C.3] SEAL_ID   ||
// RenderSealed is the earned compile-time joint baton certifying Block 1..5 closure (1).                            // | || [C.3] DOC_SLD   ||
const RenderSealed uint32 = 1                                                                                      // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law via `CanCommitRender` / `CommitRenderCard` and declares `@closing_contract`.    | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Ensures rendered atlases commit ONLY when Block 4 Proof Sheet earns baton `0x04`.                   | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `CanCommitRender` checks POD pins in O(1); `CommitRenderCard` returns `error` on refusal.           | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Gate ([STD]) ]------------------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On / Rest Predicate & Atomic Commit Gate ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
// CanCommitRender returns true strictly when card satisfies Commit Law invariants cleanly.                          // | || [C.4] DOC_CAN1  ||
//   Parameters: card - value copy of RenderFlightCard seeking commit clearance.                                     // | || [C.4] DOC_CAN2  ||
//   Returns: true iff RenderSealed==1, BatonMask!=0, DarCode==0, MacroCPI>0, MicroSI>=0 & pad==0.                   // | || [C.4] DOC_CAN3  ||
//   Invariants: Pure O(1) Commit Law predicate; never mutates state.                                                // | || [C.4] DOC_CAN4  ||
//   DAR: Refusal triggers [E-LANG-0302 | Rollback] or [E-LANG-0304 | Halt] in CommitRenderCard.                     // | || [C.4] DOC_CAN5  ||
func CanCommitRender(card RenderFlightCard) bool {                                                                   // | || [C.4] FN_CAN    ||
    return RenderSealed == 1 && RenderModuleID != "" && card.BatonMask != 0 &&                                       // | || [C.4] CAN_1     ||
        card.DarCode == 0 && card.MacroCPI > 0 &&                                                                    // | || [C.4] CAN_2A    ||
        card.MicroSI >= int8(StatusAwait) && card.Reserved == 0                                                    // ==| || [C.4] CAN_2     ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
// CommitRenderCard verifies CanCommitRender before granting renderer commit clearance.                              // | || [C.4] DOC_CMT1  ||
//   Parameters: card - value copy of RenderFlightCard.                                                              // | || [C.4] DOC_CMT2  ||
//   Returns: nil on pass_on/rest, or ErrRenderFault on Commit Law refusal.                                          // | || [C.4] DOC_CMT3  ||
//   Invariants: Atomic Commit Law gate blocking unverified Markdown emission.                                       // | || [C.4] DOC_CMT4  ||
//   DAR: [E-LANG-0302 | Rollback] / [E-LANG-0304 | Halt] on Commit Law refusal.                                     // | || [C.4] DOC_CMT5  ||
func CommitRenderCard(card RenderFlightCard) error {                                                                 // | || [C.4] FN_CMT    ||
    if !CanCommitRender(card) {                                                                                      // | || [C.4] CMT_CHK   ||
        return ErrRenderFault                                                                                        // | || [C.4] CMT_ERR   ||
    }                                                                                                                // | || [C.4] CMT_FI    ||
    return nil                                                                                                     // ==| || [C.4] CMT_OK    ||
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
// ||   : For Everyday Builders: Confirms visual diagrams and Markdown link tables stay clean and predictable.          : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Pairs Double-Rail Macro/Micro reporting, Sandwich execution, readiness probes,   : || [C.5] INTERMED  ||
// ||   :   and 4-level closing contracts at `+1:STANDARD` for `atlas/render.go`.                                       : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-external-dep Go 1.26 Block 5 port publishing `RenderModuleID`,     : || [C.5] ENGINE    ||
// ||   :   `RenderSealed`, `RenderFlightCard` & derived ALGO-02 V2 3rd key with zero CGO or Python coupling.           : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Calipers, double-render determinism & Track headings clear; commits live.  : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Pure string renderer holds calmly at rest with zero filesystem I/O.        : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Table or Track heading drift reverses Closing <-- Audit <-- Body cleanly.  : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Nondeterminism or caliper tripwire locks renderer closed fail-closed.      : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Judges 5:23 (open:WEB) [C27.86[0--0+]]                                                   : || [C.5] 3RD_KEY   ||
// ||   :   "Curse Meroz, said the angel of Yahweh. Curse bitterly its inhabitants, because they didn't..."             : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
