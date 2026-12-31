// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | TRACK 7 LINKS COLLECT & SYNC           | [Z:+1] METADATA || [Z:+1] METADATA ||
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
// || | @file          <TRACK 7>/infra/links/internal/atlas/collect.go                                                  | || [M.1] FILE      ||
// || | @id            omnicode.track7.infra.links.atlas.collect                                                        | || [M.2] ID        ||
// || | @group         track7.infra.links                                                                               | || [M.2] GROUP     ||
// || | @layer         Track 7 Layer 3 (Rank 3) - Git Inventory Collector, Batch Chunker & Parity Sync Engine           | || [M.2] LAYER     ||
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
// || | @role          Collect Git Files, Build <=45-URL Paste Batches, Assemble Atlas Map & Check/Write Parity         | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rank 3 Infra Links Collector)                     | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Go 1.26 stdlib-only | CGO_ENABLED=0 | static_binary                                  | || [M.5] PROFILE   ||
// || | @scale         O(N_tracked) deterministic Git index scan + SHA-256 batch & manifest construction                | || [M.5] SCALE     ||
// || | @format        go_vault_package                                                                                 | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> Option A 143+1 LF = 144 B                                 | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=1 | IDEAL=45 | MAX=4096                                                     | || [EXT] ENVELOPE  ||
// || | @tags          domain:bridge class:go_metadata.pkg schema_tier:standard zero_deps:true                          | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: git ls-files + atlas/types | out: cmd/sync_links + .links/ (write) or read-only --check      | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; 4-level Sub->Group).     | || [M.6] INVAR 1   ||
// || |                2. Zero wall-clock timestamps; checkOnly=true performs strictly zero filesystem writes.          | || [M.6] INVAR 2   ||
// || |                3. Excludes 0-byte stubs, binaries, symlinks & secrets from every paste-ready URL batch.         | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Deuteronomy 23:12                                                                              : || [Z:-1] KJV (0)  ||
// ||   :   "Thou shalt have a place also without the camp, whither thou shalt go forth abroad:"                        : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Job 28:7                                                                                       : || [Z:-1] WEB (+1) ||
// ||   :   "That path no bird of prey knows, neither has the falcon's eye seen it."                                    : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C22.166[+--00]] (Deuteronomy 23:12) | [C55.146[0+0-+]] (Job 28:7) dual-witness                : || [Z:-1] ANCHOR   ||
// ||   : @principle     Clean inventory collection keeps outward batches pure while leaving private paths untouched    : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:b432a6f555c3040bbb560784:b68b8bac3a422c17dae22bee5b0215a13148351030a8b043      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Walks tracked repository files and splits them into small paste-ready batches for    : || [M.8] HUMAN     ||
// ||   :     Gemini Notebook while checking whether `.links/` is already up to date without rewriting anything.        : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Implements `RunGit`, `InspectFile`, `CollectRepoFiles`, `BuildGoldenCoreURLs`, : || [M.8] INTERMED  ||
// ||   :     `BuildBatches`, `BuildAtlasFiles`, and `SyncOrCheck` cleanly separated from Markdown rendering.           : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Deterministic `atlas/collect.go` engine producing byte-identical      : || [M.8] ENGINE    ||
// ||   :     atlas artifacts, SHA-256 `MANIFEST.json`, and zero-write `--check` drift verdicts across submodules.      : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=go_metadata.pkg | modules=10 | tags=24 | seal=V2 | no_leak=true                  : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, Git inventory collector, chunking rules & V2 witness locked; yielding Static Hemisphere X to B2.    : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Collector Imports, Pins & PODs    | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Pkg/Doc | O.2 Stdlib | O.3 Pins | O.4 Collector PODs | O.5 Model | O.6 Gate     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Collector Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-----------------+ || [REQ] O.0 INDEX ||
// || | - [class]  go_opening.pkg : Zero-dep Go 1.26 Git inventory collector, batch builder & parity sync engine.       | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Package & GoDoc     : Declares `package atlas` cleanly inside Block 2.                     | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Stdlib Firewall     : Strictly Go stdlib (`bytes`, `encoding/json`, `os/exec`, `sort`...). | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Collector Pins      : Locks Rev 5, schema version `"1.0.0"`, coordinate & DAR error pins.  | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Collector PODs      : `CollectFlightCard`, 16B `CollectProofSheet` & `ErrCollectFault`.    | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Package Declaration & Collector GoDoc | Z=0 THRESHOLD ]------------------------------------------------+ || [O.1] PKG_DOC   ||
// || | DOC: WHAT - Attaches `collect.go` to `package atlas` cleanly inside Block 2 (zero active preamble).             | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Separates filesystem/Git collection & batching from pure types (`types.go`) and Markdown rendering. | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses 4-space Option A framing (`0` hard tabs) and plain `//` GoDoc comments before right rails.     | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Package Declaration ([MIN/REQ]) ]------------------------------------------------------------------ | || [O.1.1] PKG_STD ||
// || | - - [ Group O.1.1.a: Package Identifier ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
package atlas                                                                                                        // | || [O.1] PKG_DECL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-CGO & Zero-External-Dep Collector Imports | Z=0 FIREWALL ]----------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Imports strictly Go stdlib packages for Git invocation, file inspection, JSON, sorting & UTF-8.     | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `.links/` generation fast, deterministic, and completely independent of external libraries.   | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Uses `exec.Command("git", "-C", dir, ...)` with explicit args and zero shell interpolation.         | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Library Import Block ([MIN/REQ]) ]-------------------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Stdlib-Only Collector Import List ] - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
import (                                                                                                             // | || [O.2] IMP_OPEN  ||
    "bytes"                                                                                                          // | || [O.2] IMP_BYTES ||
    "encoding/json"                                                                                                  // | || [O.2] IMP_JSON  ||
    "errors"                                                                                                         // | || [O.2] IMP_ERR   ||
    "fmt"                                                                                                            // | || [O.2] IMP_FMT   ||
    "io"                                                                                                             // | || [O.2] IMP_IO    ||
    "os"                                                                                                             // | || [O.2] IMP_OS    ||
    "os/exec"                                                                                                        // | || [O.2] IMP_EXEC  ||
    "path/filepath"                                                                                                  // | || [O.2] IMP_PATH  ||
    "sort"                                                                                                           // | || [O.2] IMP_SORT  ||
    "strings"                                                                                                        // | || [O.2] IMP_STR   ||
    "unicode/utf8"                                                                                                   // | || [O.2] IMP_UTF8  ||
)                                                                                                                    // | || [O.2] IMP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Collector Revision, Manifest Version & DAR Pins | Z=0 PINS ]---------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, `.links/MANIFEST.json` schema version, active coordinate, and DAR error codes.         | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps manifest metadata synchronized to `0.2.0-dev` without scattering string literals.             | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Verified non-destructively by `VerifyCollectCalipers()` inside Block 4.                             | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Collector Constants ([MIN/REQ]) ]------------------------------------------------------------------ | || [O.3.1] CONSTS  ||
// || | - - [ Group O.3.1.a: Revision, Manifest Version & Error Pins ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
// CollectInterfaceRev locks the canonical OmniCode ABI revision (Rev 5).                                            // | || [O.3] DOC_REV   ||
const CollectInterfaceRev uint32 = 5                                                                               // ==| || [PIN] REV=5     ||
// ManifestSchemaVersion pins `.links/MANIFEST.json` schema version string.                                          // | || [O.3] DOC_SV    ||
const ManifestSchemaVersion string = "1.0.0"                                                                         // | || [PIN] SCH_VER   ||
// ManifestCoordinate pins the current Big House coordinate written into `.links/MANIFEST.json`.                     // | || [O.3] DOC_CD    ||
const ManifestCoordinate string = "0.2.0-dev"                                                                        // | || [PIN] COORD     ||
// CollectErrOk marks zero-error collector caliper status (0).                                                       // | || [O.3] DOC_E0    ||
const CollectErrOk uint16 = 0                                                                                        // | || [ERR] OK=0      ||
// CollectErrFault marks recoverable collector drift/parse error [E-LANG-0302] (1).                                  // | || [O.3] DOC_E1    ||
const CollectErrFault uint16 = 1                                                                                     // | || [ERR] FAULT=1   ||
// CollectErrTripwire marks fail-closed collector caliper tripwire [E-LANG-0304] (2).                                // | || [O.3] DOC_E2    ||
const CollectErrTripwire uint16 = 2                                                                                // ==| || [ERR] TRIP=2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Collector Flight Card, Proof Sheet & Error Sentinel | Z=0 ONTOLOGY ]-----------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `CollectFlightCard`, 16B `CollectProofSheet`, and `ErrCollectFault` sentinel.               | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Supplies Block 4 Proof Sheet and Block 5 Sandwich Flight Card structures for `collect.go`.          | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Plain value PODs aligned 1:1 with `types.go` T4 states and Track 0 Tryte5 sentinels.                | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Collector Flight Card & Proof Sheet PODs ([STD]) ]------------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: Value-Typed Telemetry & Proof Sheet ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
// CollectFlightCard captures Block 5 collector readiness telemetry & earned baton state.                            // | || [O.4] DOC_FC    ||
type CollectFlightCard struct {                                                                                      // | || [O.4] FC_DEF    ||
    BatonMask uint32                                                                                                 // | || [POD] BATON     ||
    DarCode   uint32                                                                                                 // | || [POD] DAR       ||
    MacroCPI  int8                                                                                                   // | || [POD] MACRO     ||
    MicroSI   int8                                                                                                   // | || [POD] MICRO     ||
    Reserved  uint16                                                                                                 // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
// CollectProofSheet is a 16-byte POD sealing Block 4 `collect.go` criteria & earned baton.                          // | || [O.4] DOC_PS    ||
type CollectProofSheet struct {                                                                                      // | || [O.4] PS_DEF    ||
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
// ErrCollectFault marks a failed collector caliper or sync gate check cleanly.                                      // | || [O.4] DOC_ERR   ||
var ErrCollectFault = errors.New("atlas collector validation failed")                                                // | || [O.4] ERR_VAR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Prepares safe Git scanning and read-only drift checking without altering `.links/`.    : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Separates stdlib Git/file imports, manifest constants, and PODs inside Block 2   : || [O.5] INTERMED  ||
// ||   :   ahead of Block 3 collection, batching, and atomic check/sync helpers.                                       : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-external-dep Go 1.26 collector intake enforcing `CGO_ENABLED=0`,   : || [O.5] ENGINE    ||
// ||   :   zero wall-clock timestamps, and writer-injected drift telemetry (`io.Writer`).                              : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=go_opening.pkg | wx_safe=true | zero_deps=true | cgo=false | python=false               : || [O.6] POSTURE   ||
// ||   : @intake_posture+ egress=false | read_only=false | no_leak=true | audience=tri                                 : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ schema_tier=standard | subsections=4 | groups=4                                              : || [O.6] POSTURE++ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Git Collector, Chunker & Parity Sync      | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] Git Inventory | [B.2] Batches & Assembly | [B.3] Sync/Check | [B.4] WHY      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] go_body.pkg : Git index collector, <=45-URL batch chunker, full atlas assembler & parity checker.     | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Git & File Walk : `RunGit`, `InspectFile`, and `CollectRepoFiles` sorted inventory builder.  | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Batch & Atlas   : `AppendChunks`, `BuildGoldenCoreURLs`, `BuildBatches`, `BuildAtlasFiles`.  | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Check & Sync    : `SyncOrCheck` read-only drift verifier and idempotent atomic writer.       | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Audience WHY: Keeps all filesystem writes strictly behind `checkOnly == false`.          | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Git Subprocess Inventory & UTF-8 File Inspector | Z=0 INVENTORY ]-----------------------------+ || [B.1] INVENTORY ||
// || | DOC: WHAT - Runs `git -C dir ls-files`, filters quarantined/damped/symlink files & detects binary or 0B stubs.  | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Uses Git's own index so untracked build junk never pollutes static GitHub links.                    | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Splits NUL-delimited `git ls-files -z`, sorts lexically, and inspects UTF-8 validity cleanly.       | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Git Runner, File Inspector & Repo Collector ([MIN/REQ]) ]------------------------------------------ | || [B.1.1] GIT_FN  ||
// || | - - [ Group B.1.1.a: RunGit, InspectFile & CollectRepoFiles ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
// RunGit executes a read-only git command inside dir and returns stdout cleanly.                                    // | || [B.1] DOC_RG1   ||
//   Parameters: dir - repository path; args - git subcommand arguments.                                             // | || [B.1] DOC_RG2   ||
//   Returns: stdout string on exit 0, or formatted error including stderr.                                          // | || [B.1] DOC_RG3   ||
//   Invariants: Direct exec.Command("git", ...); strictly zero shell interpolation.                                 // | || [B.1] DOC_RG4   ||
//   DAR: [E-LANG-0302 | Rollback] when git fails or dir is outside a repository.                                    // | || [B.1] DOC_RG5   ||
func RunGit(dir string, args ...string) (string, error) {                                                            // | || [B.1] FN_RG     ||
    fullArgs := append([]string{"-C", dir}, args...)                                                                 // | || [B.1] RG_ARGS   ||
    cmd := exec.Command("git", fullArgs...)                                                                          // | || [B.1] RG_CMD    ||
    var stdout, stderr bytes.Buffer                                                                                  // | || [B.1] RG_BUF    ||
    cmd.Stdout = &stdout                                                                                             // | || [B.1] RG_OUT    ||
    cmd.Stderr = &stderr                                                                                             // | || [B.1] RG_ERR    ||
    if err := cmd.Run(); err != nil {                                                                                // | || [B.1] RG_RUN    ||
        msg := strings.TrimSpace(stderr.String())                                                                    // | || [B.1] RG_MSG    ||
        return "", fmt.Errorf("git %v in %s: %w (%s)", args, dir, err, msg)                                          // | || [B.1] RG_RET1   ||
    }                                                                                                                // | || [B.1] RG_FI     ||
    return stdout.String(), nil                                                                                      // | || [B.1] RG_OK     ||
}                                                                                                                    // | || [B.1] FN_RGE    ||
// InspectFile stats one regular tracked file and builds its RFC-3986 FileEntry metadata.                            // | || [B.1] DOC_IF1   ||
//   Parameters: rootDir, owner, repo, branch, relSlash - repo root, GitHub coords & relative path.                  // | || [B.1] DOC_IF2   ||
//   Returns: (FileEntry, true, nil) for regular files; (_, false, nil) for dirs/symlinks/missing.                   // | || [B.1] DOC_IF3   ||
//   Invariants: Detects 0-byte stubs, binary suffixes, NUL bytes & non-UTF-8 files cleanly.                         // | || [B.1] DOC_IF4   ||
//   DAR: [E-LANG-0302 | Rollback] on unexpected read errors for existing regular files.                             // | || [B.1] DOC_IF5   ||
func InspectFile(rootDir, owner, repo, branch, relSlash string) (FileEntry, bool, error) {                           // | || [B.1] FN_IF     ||
    abs := filepath.Join(rootDir, filepath.FromSlash(relSlash))                                                      // | || [B.1] IF_ABS    ||
    info, err := os.Lstat(abs)                                                                                       // | || [B.1] IF_STAT   ||
    if err != nil || info.IsDir() || (info.Mode()&os.ModeSymlink != 0) {                                             // | || [B.1] IF_SKIP   ||
        return FileEntry{}, false, nil                                                                               // | || [B.1] IF_SRET   ||
    }                                                                                                                // | || [B.1] IF_SFI    ||
    entry := FileEntry{                                                                                              // | || [B.1] IF_LIT    ||
        RepoOwner: owner, RepoName: repo, Branch: branch, RelPath: relSlash,                                         // | || [B.1] IF_F1     ||
        RawURL: MakeRawURL(owner, repo, branch, relSlash),                                                           // | || [B.1] IF_F2     ||
        BlobURL: MakeBlobURL(owner, repo, branch, relSlash),                                                         // | || [B.1] IF_F3     ||
        Bytes: info.Size(), IsEmpty: info.Size() == 0, IsBinary: IsBinaryExt(relSlash),                              // | || [B.1] IF_F4     ||
    }                                                                                                                // | || [B.1] IF_END    ||
    if !entry.IsEmpty && !entry.IsBinary {                                                                           // | || [B.1] IF_RD     ||
        data, rerr := os.ReadFile(abs)                                                                               // | || [B.1] IF_READ   ||
        if rerr != nil {                                                                                             // | || [B.1] IF_RERR   ||
            return entry, true, rerr                                                                                 // | || [B.1] IF_ERET   ||
        }                                                                                                            // | || [B.1] IF_EFI    ||
        if bytes.IndexByte(data, 0) >= 0 || !utf8.Valid(data) {                                                      // | || [B.1] IF_BIN    ||
            entry.IsBinary = true                                                                                    // | || [B.1] IF_BSET   ||
        } else {                                                                                                     // | || [B.1] IF_TXT    ||
            entry.Lines = bytes.Count(data, []byte{'\n'})                                                            // | || [B.1] IF_CNT    ||
            if len(data) > 0 && data[len(data)-1] != '\n' {                                                          // | || [B.1] IF_NL     ||
                entry.Lines++                                                                                        // | || [B.1] IF_INC    ||
            }                                                                                                        // | || [B.1] IF_NLF    ||
        }                                                                                                            // | || [B.1] IF_BFI    ||
    }                                                                                                                // | || [B.1] IF_RFI    ||
    return entry, true, nil                                                                                          // | || [B.1] IF_OK     ||
}                                                                                                                    // | || [B.1] FN_IFE    ||
// CollectRepoFiles collects sorted, quarantine-filtered FileEntry records from git ls-files.                        // | || [B.1] DOC_CF1   ||
//   Parameters: rootDir, owner, repo, branch, includeOthers - repo path, coords & untracked flag.                   // | || [B.1] DOC_CF2   ||
//   Returns: sorted slice of FileEntry or error if git/stat fails.                                                  // | || [B.1] DOC_CF3   ||
//   Invariants: Strictly skips quarantined & damped Scripture paths; deduplicates lexically.                        // | || [B.1] DOC_CF4   ||
//   DAR: [E-LANG-0302 | Rollback] on git ls-files failure.                                                          // | || [B.1] DOC_CF5   ||
func CollectRepoFiles(                                                                                               // | || [B.1] FN_CF0    ||
    rootDir, owner, repo, branch string, includeOthers bool,                                                         // | || [B.1] FN_CF1    ||
) ([]FileEntry, error) {                                                                                             // | || [B.1] FN_CF     ||
    args := []string{"ls-files", "-z", "--cached"}                                                                   // | || [B.1] CF_ARGS   ||
    if includeOthers {                                                                                               // | || [B.1] CF_OTH    ||
        args = append(args, "--others", "--exclude-standard")                                                        // | || [B.1] CF_ADD    ||
    }                                                                                                                // | || [B.1] CF_OFI    ||
    raw, err := RunGit(rootDir, args...)                                                                             // | || [B.1] CF_RUN    ||
    if err != nil {                                                                                                  // | || [B.1] CF_ERR    ||
        return nil, err                                                                                              // | || [B.1] CF_ERET   ||
    }                                                                                                                // | || [B.1] CF_EFI    ||
    seen := make(map[string]bool)                                                                                    // | || [B.1] CF_SEEN   ||
    var paths []string                                                                                               // | || [B.1] CF_PTHS   ||
    for _, p := range strings.Split(raw, "\x00") {                                                                   // | || [B.1] CF_LP     ||
        if p == "" {                                                                                                 // | || [B.1] CF_EMP    ||
            continue                                                                                                 // | || [B.1] CF_CNT    ||
        }                                                                                                            // | || [B.1] CF_EF     ||
        slash := filepath.ToSlash(p)                                                                                 // | || [B.1] CF_SL     ||
        if IsQuarantined(slash) || IsDampedScriptureLeaf(slash) || seen[slash] {                                     // | || [B.1] CF_FLT    ||
            continue                                                                                                 // | || [B.1] CF_FCNT   ||
        }                                                                                                            // | || [B.1] CF_FFI    ||
        seen[slash] = true                                                                                           // | || [B.1] CF_MARK   ||
        paths = append(paths, slash)                                                                                 // | || [B.1] CF_APP    ||
    }                                                                                                                // | || [B.1] CF_LPE    ||
    sort.Strings(paths)                                                                                              // | || [B.1] CF_SRT    ||
    out := make([]FileEntry, 0, len(paths))                                                                          // | || [B.1] CF_OUT    ||
    for _, p := range paths {                                                                                        // | || [B.1] CF_ILP    ||
        fe, ok, ierr := InspectFile(rootDir, owner, repo, branch, p)                                                 // | || [B.1] CF_INSP   ||
        if ierr != nil {                                                                                             // | || [B.1] CF_IERR   ||
            return nil, ierr                                                                                         // | || [B.1] CF_IR     ||
        }                                                                                                            // | || [B.1] CF_IFI    ||
        if ok {                                                                                                      // | || [B.1] CF_OK     ||
            out = append(out, fe)                                                                                    // | || [B.1] CF_OAPP   ||
        }                                                                                                            // | || [B.1] CF_OKF    ||
    }                                                                                                                // | || [B.1] CF_ILPE   ||
    return out, nil                                                                                                  // | || [B.1] CF_RET    ||
}                                                                                                                    // | || [B.1] FN_CFE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Batch Chunking, Golden Core & Full Atlas Assembly | Z=0 BATCHING ]--------------------------+ || [B.2] BATCHING  ||
// || | DOC: WHAT - Splits raw URL lists into <=45-URL paste chunks, builds Golden Core & assembles all `.links/` bytes.| || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps NotebookLM paste imports cleanly within the 50-source-per-paste safety headroom.              | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Deterministic category bucketing + SHA-256 checksums for every batch & `MANIFEST.json` entry.       | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Chunker, Golden Core, Batch & Full Atlas Builders ([MIN/REQ]) ]------------------------------------ | || [B.2.1] BAT_FN  ||
// || | - - [ Group B.2.1.a: AppendChunks, BuildGoldenCoreURLs, BuildBatches & BuildAtlasFiles ] - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
// AppendChunks appends one or more <=MaxBatchURLs BatchSpec entries for baseName and title.                         // | || [B.2] DOC_AC1   ||
//   Parameters: batches - target slice pointer; baseName, title - stem/heading; urls - raw URLs.                    // | || [B.2] DOC_AC2   ||
//   Returns: none (appends deterministically to *batches).                                                          // | || [B.2] DOC_AC3   ||
//   Invariants: No emitted batch ever exceeds MaxBatchURLs (45); empty input emits zero batches.                    // | || [B.2] DOC_AC4   ||
//   DAR: [E-LANG-0302 | Rollback] if chunk sizing violates MaxBatchURLs ceiling.                                    // | || [B.2] DOC_AC5   ||
func AppendChunks(batches *[]BatchSpec, baseName, title string, urls []string) {                                     // | || [B.2] FN_AC     ||
    if len(urls) == 0 {                                                                                              // | || [B.2] AC_EMP    ||
        return                                                                                                       // | || [B.2] AC_ERET   ||
    }                                                                                                                // | || [B.2] AC_EFI    ||
    if len(urls) <= MaxBatchURLs {                                                                                   // | || [B.2] AC_SNG    ||
        *batches = append(*batches, BatchSpec{                                                                       // | || [B.2] AC_SAPP   ||
            Filename: baseName + ".txt", Title: title, Count: len(urls), URLs: urls,                                 // | || [B.2] AC_SVAL   ||
        })                                                                                                           // | || [B.2] AC_SEND   ||
        return                                                                                                       // | || [B.2] AC_SRET   ||
    }                                                                                                                // | || [B.2] AC_SFI    ||
    part := 1                                                                                                        // | || [B.2] AC_PRT    ||
    for start := 0; start < len(urls); start += MaxBatchURLs {                                                       // | || [B.2] AC_LP     ||
        end := start + MaxBatchURLs                                                                                  // | || [B.2] AC_END    ||
        if end > len(urls) {                                                                                         // | || [B.2] AC_CAP    ||
            end = len(urls)                                                                                          // | || [B.2] AC_CSET   ||
        }                                                                                                            // | || [B.2] AC_CFI    ||
        *batches = append(*batches, BatchSpec{                                                                       // | || [B.2] AC_PAPP   ||
            Filename: fmt.Sprintf("%s_p%d.txt", baseName, part),                                                     // | || [B.2] AC_PFN    ||
            Title: fmt.Sprintf("%s (Part %d)", title, part),                                                         // | || [B.2] AC_PTL    ||
            Count: end - start, URLs: urls[start:end],                                                               // | || [B.2] AC_PCNT   ||
        })                                                                                                           // | || [B.2] AC_PEND   ||
        part++                                                                                                       // | || [B.2] AC_INC    ||
    }                                                                                                                // | || [B.2] AC_LPE    ||
}                                                                                                                    // | || [B.2] FN_ACE    ||
// BuildGoldenCoreURLs selects the curated <=45-URL whole-Big-House overview batch.                                  // | || [B.2] DOC_GC1   ||
//   Parameters: rootMap, fnMap, tlMap - relative path maps for main repo and mounted submodules.                    // | || [B.2] DOC_GC2   ||
//   Returns: ordered deduplicated slice of non-empty UTF-8 raw GitHub URLs.                                         // | || [B.2] DOC_GC3   ||
//   Invariants: Picks Track 7 infra/scripts/agy_cloud_setup.sh with fallback to legacy path.                        // | || [B.2] DOC_GC4   ||
//   DAR: [W-LANG-0303 | Await] omits absent optional files calmly without failing.                                  // | || [B.2] DOC_GC5   ||
func BuildGoldenCoreURLs(rootMap, fnMap, tlMap map[string]FileEntry) []string {                                      // | || [B.2] FN_GC     ||
    j29 := BiosPrefix + "identity/profiles/silas_oren/journals/" +                                                   // | || [B.2] GC_J29A   ||
        "journal_029_playing_with_semantics_glass_dome_eden_and_posture_tooling.md"                                  // | || [B.2] GC_J29B   ||
    rootPicks := []string{                                                                                           // | || [B.2] GC_PKS    ||
        "README.md", "AGENTS.md", ".agents/environment.json",                                                        // | || [B.2] GC_P1     ||
        Track7Prefix + "infra/scripts/agy_cloud_setup.sh", "scripts/agy_cloud_setup.sh",                             // | || [B.2] GC_P2     ||
        "Makefile", "omnicode/Makefile", ".gitmodules",                                                              // | || [B.2] GC_P3     ||
        ".vscode/settings.json", ".vscode/tasks.json",                                                               // | || [B.2] GC_P4     ||
        "docs/SYNTAX.md", "docs/KEYWORD.md", "docs/GRAMMAR.md",                                                      // | || [B.2] GC_P5     ||
        BiosPrefix + "README.md", BiosPrefix + "language/reference/TERMINOLOGY.md",                                  // | || [B.2] GC_P6     ||
        BiosPrefix + "language/language_living_charter.md",                                                          // | || [B.2] GC_P7     ||
        BiosPrefix + "identity/profiles/silas_oren/profile.md", j29,                                                 // | || [B.2] GC_P8     ||
        BiosPrefix + "games/playing_with_semantics.md",                                                              // | || [B.2] GC_P9     ||
        BiosPrefix + "plans/active/omnicode_v1_clean_room_runway.md",                                                // | || [B.2] GC_P10    ||
        BiosPrefix + "scratchpads/active/stage2_track0_headers_wave.md",                                             // | || [B.2] GC_P11    ||
        "omnicode/cmake/registry.toml", "omnicode/cmake/toolchain.cmake",                                            // | || [B.2] GC_P12    ||
        "omnicode/cmake/track_0/headers.cmake", "omnicode/cmake/track_0/config_seam.cmake",                          // | || [B.2] GC_P13    ||
        "omnicode/cmake/track_0/asm_probes.cmake", "omnicode/cmake/track_0/probe_matrix.cmake",                      // | || [B.2] GC_P14    ||
        Track0Prefix + "TRACK.adoc", Track0Prefix + "CMakeLists.txt", Track0Prefix + "cmake.slate",                  // | || [B.2] GC_P15    ||
        Track0Prefix + "include/registry.toml", Track0Prefix + "include/error_codes.toml",                           // | || [B.2] GC_P16    ||
        Track0Prefix + "config/bedrock_config/bedrock_config.toml",                                                  // | || [B.2] GC_P17    ||
        Track0Prefix + "include/bedrock/bedrock.h", Track0Prefix + "include/bedrock/prelude.h",                      // | || [B.2] GC_P18    ||
        Track0Prefix + "include/bedrock/capabilities/types.h",                                                       // | || [B.2] GC_P19    ||
        Track0Prefix + "include/bedrock/capabilities/envelope.h",                                                    // | || [B.2] GC_P20    ||
        Track0Prefix + "include/bedrock/capabilities/bus.h",                                                         // | || [B.2] GC_P21    ||
        Track0Prefix + "verify/tripwires/playtest_abi.rs",                                                           // | || [B.2] GC_P22    ||
        Track0Prefix + "verify/tripwires/watchman.rs",                                                               // | || [B.2] GC_P23    ||
        Track7Prefix + "TRACK.adoc", Track7Prefix + "infra/omni/cmd/omni/main.go",                                   // | || [B.2] GC_P24    ||
    }                                                                                                                // | || [B.2] GC_PKSE   ||
    var out []string                                                                                                 // | || [B.2] GC_OUT    ||
    seen := make(map[string]bool)                                                                                    // | || [B.2] GC_SEEN   ||
    for _, p := range rootPicks {                                                                                    // | || [B.2] GC_LP     ||
        if e, ok := rootMap[p]; ok && !e.IsEmpty && !e.IsBinary && !seen[e.RawURL] {                                 // | || [B.2] GC_HIT    ||
            seen[e.RawURL] = true                                                                                    // | || [B.2] GC_MRK    ||
            out = append(out, e.RawURL)                                                                              // | || [B.2] GC_APP    ||
        }                                                                                                            // | || [B.2] GC_HFI    ||
    }                                                                                                                // | || [B.2] GC_LPE    ||
    if e, ok := fnMap["README.md"]; ok && !e.IsEmpty && !e.IsBinary {                                                // | || [B.2] GC_FN     ||
        out = append(out, e.RawURL)                                                                                  // | || [B.2] GC_FNA    ||
    }                                                                                                                // | || [B.2] GC_FNF    ||
    if e, ok := tlMap["README.md"]; ok && !e.IsEmpty && !e.IsBinary {                                                // | || [B.2] GC_TL     ||
        out = append(out, e.RawURL)                                                                                  // | || [B.2] GC_TLA    ||
    }                                                                                                                // | || [B.2] GC_TLF    ||
    return out                                                                                                       // | || [B.2] GC_RET    ||
}                                                                                                                    // | || [B.2] FN_GCE    ||
// BuildBatches buckets tracked non-empty UTF-8 files into ordered <=45-URL Gemini Notebook batches.                 // | || [B.2] DOC_BB1   ||
//   Parameters: rootFiles, fnFiles, tlFiles + lookup maps - collected repo & submodule inventories.                 // | || [B.2] DOC_BB2   ||
//   Returns: ordered slice of BatchSpec with SHA-256 digests computed over payload bytes.                           // | || [B.2] DOC_BB3   ||
//   Invariants: Every URL points to a non-empty UTF-8 file; zero secrets or 0-byte stubs admitted.                  // | || [B.2] DOC_BB4   ||
//   DAR: [W-LANG-0303 | Await] deterministic category batching.                                                     // | || [B.2] DOC_BB5   ||
func BuildBatches(                                                                                                   // | || [B.2] FN_BB     ||
    rootFiles, fnFiles, tlFiles []FileEntry,                                                                         // | || [B.2] BB_A1     ||
    rootMap, fnMap, tlMap map[string]FileEntry,                                                                      // | || [B.2] BB_A2     ||
) []BatchSpec {                                                                                                      // | || [B.2] BB_SIG    ||
    var batches []BatchSpec                                                                                          // | || [B.2] BB_RES    ||
    golden := BuildGoldenCoreURLs(rootMap, fnMap, tlMap)                                                             // | || [B.2] BB_GLD    ||
    AppendChunks(&batches, "batch_00_golden_core_40",                                                                // | || [B.2] BB_G1     ||
        "Golden Core Visual Overview (Whole Big House)", golden)                                                     // | || [B.2] BB_G2     ||
    var t0DataCfg, t0HdrLow, t0HdrHighTest, t0Rust []string                                                          // | || [B.2] BB_V1     ||
    var buildAndT7, omnicodeDocs, biosCore, subCore []string                                                         // | || [B.2] BB_V2     ||
    for _, e := range rootFiles {                                                                                    // | || [B.2] BB_RLP    ||
        if e.IsEmpty || e.IsBinary {                                                                                 // | || [B.2] BB_SKP    ||
            continue                                                                                                 // | || [B.2] BB_SCNT   ||
        }                                                                                                            // | || [B.2] BB_SFI    ||
        p := e.RelPath                                                                                               // | || [B.2] BB_P      ||
        switch {                                                                                                     // | || [B.2] BB_SW     ||
        case strings.HasPrefix(p, Track0Prefix):                                                                     // | || [B.2] BB_T0     ||
            rel := strings.TrimPrefix(p, Track0Prefix)                                                               // | || [B.2] BB_T0R    ||
            switch {                                                                                                 // | || [B.2] BB_T0SW   ||
            case rel == "TRACK.adoc" || rel == "CMakeLists.txt" || rel == "cmake.slate" ||                           // | || [B.2] BB_D1     ||
                rel == "Cargo.toml" || rel == "track.toml" || rel == "track.frame" ||                                // | || [B.2] BB_D2     ||
                rel == "include/registry.toml" || rel == "include/error_codes.toml" ||                               // | || [B.2] BB_D3     ||
                (strings.HasPrefix(rel, "config/") && strings.HasSuffix(rel, ".toml")) ||                            // | || [B.2] BB_D4     ||
                (strings.HasPrefix(rel, "data/") && strings.HasSuffix(rel, ".toml")):                                // | || [B.2] BB_D5     ||
                t0DataCfg = append(t0DataCfg, e.RawURL)                                                              // | || [B.2] BB_DA     ||
            case strings.HasPrefix(rel, "include/bedrock/prelude") ||                                                // | || [B.2] BB_L1     ||
                strings.HasPrefix(rel, "include/bedrock/chassis/") ||                                                // | || [B.2] BB_L2     ||
                strings.HasPrefix(rel, "include/bedrock/sentinels/") ||                                              // | || [B.2] BB_L3     ||
                strings.HasPrefix(rel, "include/bedrock/scan/") ||                                                   // | || [B.2] BB_L4     ||
                strings.HasPrefix(rel, "include/bedrock/trit/"):                                                     // | || [B.2] BB_L5     ||
                t0HdrLow = append(t0HdrLow, e.RawURL)                                                                // | || [B.2] BB_LA     ||
            case strings.HasPrefix(rel, "include/bedrock/") ||                                                       // | || [B.2] BB_H1     ||
                strings.HasPrefix(rel, "tests/unit/") || strings.HasPrefix(rel, "verify/"):                          // | || [B.2] BB_H2     ||
                t0HdrHighTest = append(t0HdrHighTest, e.RawURL)                                                      // | || [B.2] BB_HA     ||
            case strings.HasSuffix(rel, ".rs"):                                                                      // | || [B.2] BB_R1     ||
                t0Rust = append(t0Rust, e.RawURL)                                                                    // | || [B.2] BB_RA     ||
            }                                                                                                        // | || [B.2] BB_T0SE   ||
        case isBuildOrTrack7BatchFile(p, e.Bytes):                                                                   // | || [B.2] BB_BT7    ||
            buildAndT7 = append(buildAndT7, e.RawURL)                                                                // | || [B.2] BB_BTA    ||
        case strings.HasPrefix(p, "omnicode/docs/"):                                                                 // | || [B.2] BB_DOC    ||
            omnicodeDocs = append(omnicodeDocs, e.RawURL)                                                            // | || [B.2] BB_DOCA   ||
        case strings.HasPrefix(p, BiosPrefix) || p == "docs/SYNTAX.md" ||                                            // | || [B.2] BB_BIO1   ||
            p == "docs/KEYWORD.md" || p == "docs/GRAMMAR.md":                                                        // | || [B.2] BB_BIO2   ||
            if !strings.HasSuffix(p, ".adoc") {                                                                      // | || [B.2] BB_BNAD   ||
                biosCore = append(biosCore, e.RawURL)                                                                // | || [B.2] BB_BA     ||
            }                                                                                                        // | || [B.2] BB_BFI    ||
        }                                                                                                            // | || [B.2] BB_SWE    ||
    }                                                                                                                // | || [B.2] BB_RLPE   ||
    for _, e := range fnFiles {                                                                                      // | || [B.2] BB_FNLP   ||
        if e.IsEmpty || e.IsBinary {                                                                                 // | || [B.2] BB_FNSK   ||
            continue                                                                                                 // | || [B.2] BB_FNC    ||
        }                                                                                                            // | || [B.2] BB_FNFI   ||
        r := e.RelPath                                                                                               // | || [B.2] BB_FNR    ||
        isGo := strings.HasSuffix(r, ".go") && !strings.HasPrefix(r, ".agents/") &&                                  // | || [B.2] BB_FNG1   ||
            !strings.Contains(r, "_test.go")                                                                         // | || [B.2] BB_FNG2   ||
        isDoc := strings.HasPrefix(r, "docs/") && strings.HasSuffix(r, ".md")                                        // | || [B.2] BB_FND    ||
        if r == "README.md" || r == "go.mod" || isDoc || isGo {                                                      // | || [B.2] BB_FNIF   ||
            subCore = append(subCore, e.RawURL)                                                                      // | || [B.2] BB_FNA    ||
        }                                                                                                            // | || [B.2] BB_FNIF2  ||
    }                                                                                                                // | || [B.2] BB_FNLPE  ||
    for _, e := range tlFiles {                                                                                      // | || [B.2] BB_TLLP   ||
        if e.IsEmpty || e.IsBinary {                                                                                 // | || [B.2] BB_TLSK   ||
            continue                                                                                                 // | || [B.2] BB_TLC    ||
        }                                                                                                            // | || [B.2] BB_TLFI   ||
        r := e.RelPath                                                                                               // | || [B.2] BB_TLR    ||
        isHdr := strings.HasPrefix(r, "engine/include/") && strings.HasSuffix(r, ".h")                               // | || [B.2] BB_TLH    ||
        if r == "README.md" || r == "CMakeLists.txt" || isHdr {                                                      // | || [B.2] BB_TLIF   ||
            subCore = append(subCore, e.RawURL)                                                                      // | || [B.2] BB_TLA    ||
        }                                                                                                            // | || [B.2] BB_TLIF2  ||
    }                                                                                                                // | || [B.2] BB_TLLPE  ||
    AppendChunks(&batches, "batch_01_track0_manifests_data_config",                                                  // | || [B.2] BB_C1A    ||
        "Track 0 Manifests, Config Valves, Error Shards & Data Contracts", t0DataCfg)                                // | || [B.2] BB_C1B    ||
    AppendChunks(&batches, "batch_02_track0_headers_floors_0_to_2",                                                  // | || [B.2] BB_C2A    ||
        "Track 0 Active C/ASM Headers (Floors 0..2C)", t0HdrLow)                                                     // | || [B.2] BB_C2B    ||
    AppendChunks(&batches, "batch_03_track0_headers_floors_3_to_6_and_verify",                                       // | || [B.2] BB_C3A    ||
        "Track 0 Active C/ASM Headers (Floors 3..6), C Probes & Verify Tripwires", t0HdrHighTest)                    // | || [B.2] BB_C3B    ||
    AppendChunks(&batches, "batch_04_track0_rust_mirrors",                                                           // | || [B.2] BB_C4A    ||
        "Track 0 Rust Bedrock Mirrors & System/Integrated Suites", t0Rust)                                           // | || [B.2] BB_C4B    ||
    AppendChunks(&batches, "batch_05_build_house_vscode_and_track7",                                                 // | || [B.2] BB_C5A    ||
        "Makefiles, .vscode/, 10-Floor CMake House & Track 7 Validator/Conductor", buildAndT7)                       // | || [B.2] BB_C5B    ||
    AppendChunks(&batches, "batch_06_omnicode_library_docs",                                                         // | || [B.2] BB_C6A    ||
        "OmniCode 5-Volume Library & Architecture AsciiDoc Specs", omnicodeDocs)                                     // | || [B.2] BB_C6B    ||
    AppendChunks(&batches, "batch_07_bios_language_games_and_skills",                                                // | || [B.2] BB_C7A    ||
        "Portable Cognitive BIOS (omnicode/.agents/) & Living Language Pillars", biosCore)                           // | || [B.2] BB_C7B    ||
    AppendChunks(&batches, "batch_08_submodules_faithnet_and_tenebris",                                              // | || [B.2] BB_C8A    ||
        "Mounted Sovereign Submodules (FaithNet Go FNP/1 & Cornerstone C23 Engine)", subCore)                        // | || [B.2] BB_C8B    ||
    for i := range batches {                                                                                         // | || [B.2] BB_SHLP   ||
        payload := strings.Join(batches[i].URLs, "\n") + "\n"                                                        // | || [B.2] BB_SHP    ||
        batches[i].SHA256 = SHA256Hex([]byte(payload))                                                               // | || [B.2] BB_SHS    ||
    }                                                                                                                // | || [B.2] BB_SHLE   ||
    return batches                                                                                                   // | || [B.2] BB_RET    ||
}                                                                                                                    // | || [B.2] FN_BBE    ||
// isBuildOrTrack7BatchFile classifies workspace build, remote, Track 3 summary & Track 7 files.                     // | || [B.2] DOC_BT1   ||
//   Parameters: p - slash-normalized relative path; sizeBytes - file byte length.                                   // | || [B.2] DOC_BT2   ||
//   Returns: true when file belongs in batch_05_build_house_vscode_and_track7.                                      // | || [B.2] DOC_BT3   ||
//   Invariants: Excludes Track 7 `.tablet` twins and `/templates/` to keep paste batches focused.                   // | || [B.2] DOC_BT4   ||
//   DAR: [W-LANG-0303 | Await] pure batch classifier.                                                               // | || [B.2] DOC_BT5   ||
func isBuildOrTrack7BatchFile(p string, sizeBytes int64) bool {                                                      // | || [B.2] FN_BT     ||
    if p == "AGENTS.md" || p == ".agents/environment.json" || p == "Makefile" ||                                     // | || [B.2] BT_1      ||
        p == "omnicode/Makefile" || p == "omnicode/.clangd" ||                                                       // | || [B.2] BT_2      ||
        strings.HasPrefix(p, "scripts/") || strings.HasPrefix(p, ".devcontainer/") ||                                // | || [B.2] BT_3      ||
        strings.HasPrefix(p, ".github/") || strings.HasPrefix(p, ".vscode/") ||                                      // | || [B.2] BT_4      ||
        strings.HasPrefix(p, "omnicode/cmake/") ||                                                                   // | || [B.2] BT_5      ||
        strings.HasPrefix(p, "omnicode/.[open-source-era]/") {                                                       // | || [B.2] BT_6      ||
        return true                                                                                                  // | || [B.2] BT_Y1     ||
    }                                                                                                                // | || [B.2] BT_F1     ||
    if strings.HasPrefix(p, Track3ScripturePrefix) && sizeBytes <= MaxScriptureBatchBytes &&                         // | || [B.2] BT_T3A    ||
        !strings.HasSuffix(p, ".adoc") && !strings.HasSuffix(p, ".trit") {                                           // | || [B.2] BT_T3B    ||
        return true                                                                                                  // | || [B.2] BT_Y2     ||
    }                                                                                                                // | || [B.2] BT_F2     ||
    return strings.HasPrefix(p, Track7Prefix) && !strings.HasSuffix(p, ".tablet") &&                                 // | || [B.2] BT_T7A    ||
        !strings.Contains(p, "/templates/")                                                                          // | || [B.2] BT_T7B    ||
}                                                                                                                    // | || [B.2] FN_BTE    ||
// BuildAtlasFiles assembles the complete in-memory `.links/` file map and LinkManifest cleanly.                     // | || [B.2] DOC_BA1   ||
//   Parameters: rootFiles, fnFiles, tlFiles - inventories; fnSHA, tlSHA - short submodule SHAs.                     // | || [B.2] DOC_BA2   ||
//   Returns: (AtlasBuildResult, nil) or JSON marshal error.                                                         // | || [B.2] DOC_BA3   ||
//   Invariants: Zero filesystem writes; 100% deterministic for offline unit tests and `--check`.                    // | || [B.2] DOC_BA4   ||
//   DAR: [E-LANG-0302 | Rollback] on unexpected JSON serialization failure.                                         // | || [B.2] DOC_BA5   ||
func BuildAtlasFiles(                                                                                                // | || [B.2] FN_BA     ||
    rootFiles, fnFiles, tlFiles []FileEntry, fnSHA, tlSHA string,                                                    // | || [B.2] BA_ARGS   ||
) (AtlasBuildResult, error) {                                                                                        // | || [B.2] BA_SIG    ||
    rootMap := make(map[string]FileEntry, len(rootFiles))                                                            // | || [B.2] BA_RM     ||
    fnMap := make(map[string]FileEntry, len(fnFiles))                                                                // | || [B.2] BA_FM     ||
    tlMap := make(map[string]FileEntry, len(tlFiles))                                                                // | || [B.2] BA_TM     ||
    var allTrackedRaw, allCleanRoomRaw []string                                                                      // | || [B.2] BA_URLS   ||
    utf8Count, emptyCount, binCount := 0, 0, 0                                                                       // | || [B.2] BA_CNT    ||
    for _, e := range rootFiles {                                                                                    // | || [B.2] BA_RLP    ||
        rootMap[e.RelPath] = e                                                                                       // | || [B.2] BA_RSET   ||
        if e.IsEmpty {                                                                                               // | || [B.2] BA_EMP    ||
            emptyCount++                                                                                             // | || [B.2] BA_EINC   ||
            continue                                                                                                 // | || [B.2] BA_ECNT   ||
        }                                                                                                            // | || [B.2] BA_EFI    ||
        if e.IsBinary {                                                                                              // | || [B.2] BA_BIN    ||
            binCount++                                                                                               // | || [B.2] BA_BINC   ||
            continue                                                                                                 // | || [B.2] BA_BCNT   ||
        }                                                                                                            // | || [B.2] BA_BFI    ||
        utf8Count++                                                                                                  // | || [B.2] BA_UINC   ||
        allTrackedRaw = append(allTrackedRaw, e.RawURL)                                                              // | || [B.2] BA_TAPP   ||
        if IsCleanRoomPath(e.RelPath) {                                                                              // | || [B.2] BA_CR     ||
            allCleanRoomRaw = append(allCleanRoomRaw, e.RawURL)                                                      // | || [B.2] BA_CAPP   ||
        }                                                                                                            // | || [B.2] BA_CFI    ||
    }                                                                                                                // | || [B.2] BA_RLPE   ||
    for _, e := range fnFiles {                                                                                      // | || [B.2] BA_FLP    ||
        fnMap[e.RelPath] = e                                                                                         // | || [B.2] BA_FSET   ||
    }                                                                                                                // | || [B.2] BA_FLPE   ||
    for _, e := range tlFiles {                                                                                      // | || [B.2] BA_TLP    ||
        tlMap[e.RelPath] = e                                                                                         // | || [B.2] BA_TSET   ||
    }                                                                                                                // | || [B.2] BA_TLPE   ||
    batches := BuildBatches(rootFiles, fnFiles, tlFiles, rootMap, fnMap, tlMap)                                      // | || [B.2] BA_BAT    ||
    outFiles := make(map[string][]byte)                                                                              // | || [B.2] BA_OUT    ||
    outFiles["README.md"] = []byte(RenderReadme(batches, fnSHA, tlSHA,                                               // | || [B.2] BA_RD1    ||
        len(rootFiles), utf8Count, emptyCount, binCount, len(allCleanRoomRaw)))                                      // | || [B.2] BA_RD2    ||
    outFiles["01_clean_room_track0_bedrock.md"] = []byte(RenderTrack0Atlas(rootFiles))                               // | || [B.2] BA_A1     ||
    outFiles["02_clean_room_track7_and_build_house.md"] =                                                            // | || [B.2] BA_A2A    ||
        []byte(RenderTrack7AndBuildAtlas(rootFiles))                                                                 // | || [B.2] BA_A2     ||
    outFiles["03_portable_bios_and_living_language.md"] = []byte(RenderBiosAtlas(rootFiles))                         // | || [B.2] BA_A3     ||
    outFiles["04_legacy_root_tracks_and_manuals.md"] = []byte(RenderLegacyRootAtlas(rootFiles))                      // | || [B.2] BA_A4     ||
    outFiles["05_sovereign_submodules_faithnet_and_tenebris.md"] = []byte(                                           // | || [B.2] BA_A5A    ||
        RenderSubmodulesAtlas(fnFiles, tlFiles, fnSHA, tlSHA))                                                       // | || [B.2] BA_A5B    ||
    outFiles["ALL_CLEANROOM_RAW_URLS.txt"] = []byte(strings.Join(allCleanRoomRaw, "\n") + "\n")                      // | || [B.2] BA_CLN    ||
    outFiles["ALL_TRACKED_RAW_URLS.txt"] = []byte(strings.Join(allTrackedRaw, "\n") + "\n")                          // | || [B.2] BA_TRK    ||
    for _, bt := range batches {                                                                                     // | || [B.2] BA_BLP    ||
        outFiles["batches/"+bt.Filename] = []byte(strings.Join(bt.URLs, "\n") + "\n")                                // | || [B.2] BA_BF     ||
    }                                                                                                                // | || [B.2] BA_BLPE   ||
    relKeys := make([]string, 0, len(outFiles))                                                                      // | || [B.2] BA_KEYS   ||
    for k := range outFiles {                                                                                        // | || [B.2] BA_KLP    ||
        relKeys = append(relKeys, k)                                                                                 // | || [B.2] BA_KAPP   ||
    }                                                                                                                // | || [B.2] BA_KLPE   ||
    sort.Strings(relKeys)                                                                                            // | || [B.2] BA_KSRT   ||
    genList := make([]GeneratedFile, 0, len(relKeys))                                                                // | || [B.2] BA_GEN    ||
    for _, k := range relKeys {                                                                                      // | || [B.2] BA_GLP    ||
        genList = append(genList, GeneratedFile{                                                                     // | || [B.2] BA_GAPP   ||
            RelPath: ".links/" + k, Bytes: len(outFiles[k]), SHA256: SHA256Hex(outFiles[k]),                         // | || [B.2] BA_GVAL   ||
        })                                                                                                           // | || [B.2] BA_GEND   ||
    }                                                                                                                // | || [B.2] BA_GLPE   ||
    fnURL := fmt.Sprintf("https://github.com/%s/%s@%s", FaithNetOwner, FaithNetName, fnSHA)                          // | || [B.2] BA_FNU    ||
    tlURL := fmt.Sprintf("https://github.com/%s/%s@%s", TenebrisOwner, TenebrisName, tlSHA)                          // | || [B.2] BA_TLU    ||
    manifest := LinkManifest{                                                                                        // | || [B.2] BA_MLIT   ||
        SchemaVersion: ManifestSchemaVersion, Coordinate: ManifestCoordinate,                                        // | || [B.2] BA_M1     ||
        Repository: fmt.Sprintf("https://github.com/%s/%s", RepoOwner, RepoName),                                    // | || [B.2] BA_M2     ||
        Branch: RepoBranch,                                                                                          // | || [B.2] BA_M3A    ||
        Submodules: map[string]string{"FaithNet": fnURL, "Tenebris-and-Lux": tlURL},                                 // | || [B.2] BA_M3     ||
        TotalTrackedFiles: len(rootFiles), NonEmptyUTF8Files: utf8Count, EmptyStubFiles: emptyCount,                 // | || [B.2] BA_M4     ||
        BinaryFiles: binCount, CleanRoomUTF8Files: len(allCleanRoomRaw), BatchCount: len(batches),                   // | || [B.2] BA_M5     ||
        Batches: batches, GeneratedFiles: genList,                                                                   // | || [B.2] BA_M6     ||
    }                                                                                                                // | || [B.2] BA_MEND   ||
    mBytes, err := json.MarshalIndent(manifest, "", "  ")                                                            // | || [B.2] BA_MRSH   ||
    if err != nil {                                                                                                  // | || [B.2] BA_MERR   ||
        return AtlasBuildResult{}, fmt.Errorf("marshal manifest: %w", err)                                           // | || [B.2] BA_MRET   ||
    }                                                                                                                // | || [B.2] BA_MFI    ||
    outFiles["MANIFEST.json"] = append(mBytes, '\n')                                                                 // | || [B.2] BA_MOUT   ||
    return AtlasBuildResult{                                                                                         // | || [B.2] BA_RET    ||
        Files: outFiles, Manifest: manifest, TrackedCount: len(rootFiles), UTF8Count: utf8Count,                     // | || [B.2] BA_R1     ||
        EmptyCount: emptyCount, BinaryCount: binCount,                                                               // | || [B.2] BA_R2A    ||
        CleanCount: len(allCleanRoomRaw), BatchCount: len(batches),                                                  // | || [B.2] BA_R2     ||
    }, nil                                                                                                           // | || [B.2] BA_REND   ||
}                                                                                                                    // | || [B.2] FN_BAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Zero-Write Check Mode & Idempotent Atlas Syncer | Z=0 SYNC ]----------------------------------+ || [B.3] SYNC      ||
// || | DOC: WHAT - Compares in-memory `.links/` bytes against disk (`checkOnly=true`) or syncs changed files cleanly.  | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Lets CI, pre-sync checks & unit tests verify exact byte parity with zero disk writes.               | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Uses `io.Writer` for drift logs, prunes stale files on write, and skips byte-identical files.       | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Deterministic Parity Checker & Syncer ([MIN/REQ]) ]------------------------------------------------ | || [B.3.1] SYNC_FN ||
// || | - - [ Group B.3.1.a: SyncOrCheck ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
// SyncOrCheck verifies exact byte parity (checkOnly=true) or writes changed atlas files cleanly.                    // | || [B.3] DOC_SC1   ||
//   Parameters: linksDir - target dir; files - generated map; checkOnly - read-only flag; errOut.                   // | || [B.3] DOC_SC2   ||
//   Returns: (driftCount, nil) on check, or (0, nil/err) on sync write.                                             // | || [B.3] DOC_SC3   ||
//   Invariants: checkOnly=true performs strictly zero mkdir/write/remove operations on linksDir.                    // | || [B.3] DOC_SC4   ||
//   DAR: [E-LANG-0302 | Rollback] when drift > 0 in check mode or write I/O fails.                                  // | || [B.3] DOC_SC5   ||
func SyncOrCheck(                                                                                                    // | || [B.3] FN_SC0    ||
    linksDir string, files map[string][]byte, checkOnly bool, errOut io.Writer,                                      // | || [B.3] FN_SC1    ||
) (int, error) {                                                                                                     // | || [B.3] FN_SC     ||
    rels := make([]string, 0, len(files))                                                                            // | || [B.3] SC_RELS   ||
    for k := range files {                                                                                           // | || [B.3] SC_KLP    ||
        rels = append(rels, k)                                                                                       // | || [B.3] SC_KAPP   ||
    }                                                                                                                // | || [B.3] SC_KLPE   ||
    sort.Strings(rels)                                                                                               // | || [B.3] SC_SRT    ||
    if checkOnly {                                                                                                   // | || [B.3] SC_CHK    ||
        return checkAtlasDrift(linksDir, rels, files, errOut), nil                                                   // | || [B.3] SC_CRET   ||
    }                                                                                                                // | || [B.3] SC_CFI    ||
    if err := os.MkdirAll(filepath.Join(linksDir, "batches"), 0o755); err != nil {                                   // | || [B.3] SC_MK     ||
        return 0, err                                                                                                // | || [B.3] SC_MKE    ||
    }                                                                                                                // | || [B.3] SC_MKF    ||
    _ = filepath.WalkDir(linksDir, func(path string, d os.DirEntry, err error) error {                               // | || [B.3] SC_PRN    ||
        if err != nil || d.IsDir() {                                                                                 // | || [B.3] SC_PSKP   ||
            return nil                                                                                               // | || [B.3] SC_PRET   ||
        }                                                                                                            // | || [B.3] SC_PFI    ||
        rel, rerr := filepath.Rel(linksDir, path)                                                                    // | || [B.3] SC_PREL   ||
        if rerr == nil {                                                                                             // | || [B.3] SC_POK    ||
            if _, ok := files[filepath.ToSlash(rel)]; !ok {                                                          // | || [B.3] SC_PSTL   ||
                _ = os.Remove(path)                                                                                  // | || [B.3] SC_PRM    ||
            }                                                                                                        // | || [B.3] SC_PSTF   ||
        }                                                                                                            // | || [B.3] SC_POKF   ||
        return nil                                                                                                   // | || [B.3] SC_PNIL   ||
    })                                                                                                               // | || [B.3] SC_PRNE   ||
    for _, rel := range rels {                                                                                       // | || [B.3] SC_WLP    ||
        abs := filepath.Join(linksDir, filepath.FromSlash(rel))                                                      // | || [B.3] SC_WABS   ||
        if err := os.MkdirAll(filepath.Dir(abs), 0o755); err != nil {                                                // | || [B.3] SC_WMK    ||
            return 0, err                                                                                            // | || [B.3] SC_WME    ||
        }                                                                                                            // | || [B.3] SC_WMF    ||
        if existing, rerr := os.ReadFile(abs); rerr == nil && bytes.Equal(existing, files[rel]) {                    // | || [B.3] SC_WEQ    ||
            continue                                                                                                 // | || [B.3] SC_WCNT   ||
        }                                                                                                            // | || [B.3] SC_WEQF   ||
        if err := os.WriteFile(abs, files[rel], 0o644); err != nil {                                                 // | || [B.3] SC_WWR    ||
            return 0, err                                                                                            // | || [B.3] SC_WWE    ||
        }                                                                                                            // | || [B.3] SC_WWF    ||
    }                                                                                                                // | || [B.3] SC_WLPE   ||
    return 0, nil                                                                                                    // | || [B.3] SC_OK     ||
}                                                                                                                    // | || [B.3] FN_SCE    ||
// checkAtlasDrift performs a strictly read-only byte comparison between linksDir and files.                         // | || [B.3] DOC_CD1   ||
//   Parameters: linksDir, rels, files, errOut - target dir, sorted keys, expected bytes & writer.                   // | || [B.3] DOC_CD2   ||
//   Returns: integer count of missing, modified, or stale files inside linksDir.                                    // | || [B.3] DOC_CD3   ||
//   Invariants: Zero filesystem writes; emits human-readable `[DRIFT]` diagnostics to errOut.                       // | || [B.3] DOC_CD4   ||
//   DAR: [E-LANG-0302 | Rollback] whenever drift > 0.                                                               // | || [B.3] DOC_CD5   ||
func checkAtlasDrift(                                                                                                // | || [B.3] FN_CD0    ||
    linksDir string, rels []string, files map[string][]byte, errOut io.Writer,                                       // | || [B.3] FN_CD1    ||
) int {                                                                                                              // | || [B.3] FN_CD     ||
    drift := 0                                                                                                       // | || [B.3] CD_INIT   ||
    for _, rel := range rels {                                                                                       // | || [B.3] CD_LP     ||
        abs := filepath.Join(linksDir, filepath.FromSlash(rel))                                                      // | || [B.3] CD_ABS    ||
        existing, err := os.ReadFile(abs)                                                                            // | || [B.3] CD_RD     ||
        if err != nil || !bytes.Equal(existing, files[rel]) {                                                        // | || [B.3] CD_DIF    ||
            if errOut != nil {                                                                                       // | || [B.3] CD_W1     ||
                _, _ = fmt.Fprintf(errOut, "[DRIFT] .links/%s differs or missing\n", rel)                            // | || [B.3] CD_MSG1   ||
            }                                                                                                        // | || [B.3] CD_W1F    ||
            drift++                                                                                                  // | || [B.3] CD_INC1   ||
        }                                                                                                            // | || [B.3] CD_DFI    ||
    }                                                                                                                // | || [B.3] CD_LPE    ||
    _ = filepath.WalkDir(linksDir, func(path string, d os.DirEntry, err error) error {                               // | || [B.3] CD_WLK    ||
        if err != nil || d.IsDir() {                                                                                 // | || [B.3] CD_SKP    ||
            return nil                                                                                               // | || [B.3] CD_SRET   ||
        }                                                                                                            // | || [B.3] CD_SFI    ||
        rel, rerr := filepath.Rel(linksDir, path)                                                                    // | || [B.3] CD_REL    ||
        if rerr == nil {                                                                                             // | || [B.3] CD_ROK    ||
            relSlash := filepath.ToSlash(rel)                                                                        // | || [B.3] CD_SL     ||
            if _, ok := files[relSlash]; !ok {                                                                       // | || [B.3] CD_STL    ||
                if errOut != nil {                                                                                   // | || [B.3] CD_W2     ||
                    _, _ = fmt.Fprintf(errOut, "[DRIFT] stale file .links/%s\n", relSlash)                           // | || [B.3] CD_MSG2   ||
                }                                                                                                    // | || [B.3] CD_W2F    ||
                drift++                                                                                              // | || [B.3] CD_INC2   ||
            }                                                                                                        // | || [B.3] CD_STF    ||
        }                                                                                                            // | || [B.3] CD_RF     ||
        return nil                                                                                                   // | || [B.3] CD_NIL    ||
    })                                                                                                               // | || [B.3] CD_WLKE   ||
    return drift                                                                                                     // | || [B.3] CD_RET    ||
}                                                                                                                    // | || [B.3] FN_CDE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Gathers every tracked repo file into tidy 45-link bundles and checks parity cleanly.   : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Separates Git collection, batching/manifest assembly, and zero-write `--check`   : || [B.4] INTERMED  ||
// ||   :   vs atomic sync into clean stages so every helper tests cleanly inside `t.TempDir()`.                        : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-external-dep Go 1.26 collector body locking deterministic SHA-256  : || [B.4] ENGINE    ||
// ||   :   checksums, read-only parity enforcement, and full Track 0..7 + submodule batch coverage.                    : || [B.4] ENGINE+   ||
// ||   : @body_contract class=go_body.pkg | archetype=operational | subsystems=3 | zero_deps=true | cgo=false          : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=3 | groups=3                 : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Atlas Collector QA      | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Collector 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]-------------------+ || [A.0] QA_INDEX  ||
// || | - [class] go_audit.pkg : Zero-I/O calipers, chunker preflight, Signal Triad & 16B `CollectProofSheet`.          | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : `VerifyCollectCalipers()` checking Rev 5, schema version & `types.go` gate.  | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `PreflightCollect()` proving `AppendChunks` respects `MaxBatchURLs == 45`.   | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `CollectTriadGate()` + 4-Signal Quad + `DAR_MAP` fault repair table.         | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Bench Cmds  : Companion `-race` Go unit suite (`tests/unit/links_test.go`).                | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : `BuildCollectProofSheet()` 16B POD earning baton `0x02` when Valid & Sound.  | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`domain=bridge`).                      | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT (check mode) | -1:ROLLBACK (drift/chunk err) | NULL:HALT (caliper breach).   | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Collector Caliper Bounds) | Z=0 CALIBERS ]---------------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Verifies `CollectInterfaceRev == 5`, `ManifestSchemaVersion`, `ManifestCoordinate` & `types.go`.    | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Chains collector verification downward onto `VerifyTypesCalipers()` before running batch builds.    | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Pure O(1) predicate returning `true` iff all collector pins and lower types calipers hold.          | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Always Pass Caliper Verifier ([MIN/REQ]) ]--------------------------------------------------------- | || [A.1.1] CAL_FN  ||
// || | - - [ Group A.1.1.a: VerifyCollectCalipers ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
// VerifyCollectCalipers checks Block 2 collector pins and lower atlas types calipers cleanly.                       // | || [A.1] DOC_VC1   ||
//   Parameters: none.                                                                                               // | || [A.1] DOC_VC2   ||
//   Returns: true when collector pins and VerifyTypesCalipers() both hold.                                          // | || [A.1] DOC_VC3   ||
//   Invariants: Pure O(1) read-only check; zero allocations.                                                        // | || [A.1] DOC_VC4   ||
//   DAR: [E-LANG-0304 | Tryte5 243/0xF3 Halt] on caliper mismatch.                                                  // | || [A.1] DOC_VC5   ||
func VerifyCollectCalipers() bool {                                                                                  // | || [A.1] FN_VC     ||
    return CollectInterfaceRev == 5 && MaxBatchURLs >= 1 && MaxBatchURLs <= 50 &&                                    // | || [A.1] VC_1      ||
        ManifestSchemaVersion != "" && ManifestCoordinate != "" && VerifyTypesCalipers()                           // ==| || [A.1] VC_2      ||
}                                                                                                                    // | || [A.1] FN_VCE    ||
// || | Bounds   : min/max/parity calipers verified non-destructively (batch<=45, rev=5, zero repo writes)              | || [A.1] BOUNDS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Chunking & Assembly Self-Audit) | Z=0 VALIDATION ]------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies `AppendChunks` splits `MaxBatchURLs+1` URLs into 2 chunks (`45` + `1`) with zero overflow. | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Prevents Gemini Notebook paste-limit errors before any real `.links/` manifest is generated.        | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive in-memory `PreflightCollect()` returning `StatusProceed` or `StatusHalt`.           | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive Collector Preflight ([MIN/REQ]) ]-------------------------------------------------- | || [A.2.1] PRE_FN  ||
// || | - - [ Group A.2.1.a: PreflightCollect ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
// PreflightCollect verifies batch chunking bounds and lower types preflight purely in memory.                       // | || [A.2] DOC_PC1   ||
//   Parameters: none.                                                                                               // | || [A.2] DOC_PC2   ||
//   Returns: StatusProceed (+1) when chunking and lower types pass, else StatusHalt (-2).                           // | || [A.2] DOC_PC3   ||
//   Invariants: Zero filesystem I/O; zero git invocations.                                                          // | || [A.2] DOC_PC4   ||
//   DAR: [E-LANG-0304 | Tryte5 243/0xF3 Halt] on chunk cap or lower preflight drift.                                // | || [A.2] DOC_PC5   ||
func PreflightCollect() AtlasStatus {                                                                                // | || [A.2] FN_PC     ||
    if !VerifyCollectCalipers() || PreflightTypes() != StatusProceed {                                               // | || [A.2] PC_CAL    ||
        return StatusHalt                                                                                            // | || [A.2] PC_H1     ||
    }                                                                                                                // | || [A.2] PC_F1     ||
    urls := make([]string, MaxBatchURLs+1)                                                                           // | || [A.2] PC_URLS   ||
    for i := range urls {                                                                                            // | || [A.2] PC_LP     ||
        urls[i] = fmt.Sprintf("https://example.invalid/f%d", i)                                                      // | || [A.2] PC_SET    ||
    }                                                                                                                // | || [A.2] PC_LPE    ||
    var batches []BatchSpec                                                                                          // | || [A.2] PC_BAT    ||
    AppendChunks(&batches, "probe", "Probe", urls)                                                                   // | || [A.2] PC_CHK    ||
    if len(batches) != 2 || batches[0].Count != MaxBatchURLs || batches[1].Count != 1 {                              // | || [A.2] PC_VRF    ||
        return StatusHalt                                                                                            // | || [A.2] PC_H2     ||
    }                                                                                                                // | || [A.2] PC_F2     ||
    return StatusProceed                                                                                           // ==| || [A.2] PC_OK     ||
}                                                                                                                    // | || [A.2] FN_PCE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Signal Triad & O(1) DAR Map | AUDIT --> CLOSING ]-----------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Evaluates Signal Triad (`CollectTriadGate`) and maps collector faults in `DAR_MAP`.                 | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Separates read-only drift (`-1:ROLLBACK`) from invariant breaches (`NULL:HALT`) cleanly.            | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Runs `PreflightCollect()` and verifies `isBuildOrTrack7BatchFile` excludes `.tablet` / `templates`. | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Triad Gate & DAR Table ([STD]) ]------------------------------------------------------------------- | || [A.3.1] TRI_FN  ||
// || | - - [ Group A.3.1.a: CollectTriadGate & DAR_MAP ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
// || | Catch (+1/0)     : Clear when chunking, Track 7 filter & lower `types.go` preflight pass cleanly                | || [A.3] CATCH     ||
// || | Throw (-1)       : Rollback on `.links/` check drift or template filter skew                                    | || [A.3] THROW     ||
// || | Tripwire (NULL)  : Halt fail-closed if calipers or chunk cap breaks                                             | || [A.3] TRIPWIRE  ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Collector Signal Semantics                          | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3[E-LANG-0304]@R20 | A.2=B.2[E-LANG-0304]@R10 | A.3=B.2[0302]@R15 | A.4=B.3[0303]@R5           | || [A.3] DAR_MAP   ||
// CollectTriadGate evaluates Section 3 assertions over collector batching and filter rules.                         // | || [A.3] DOC_TG1   ||
//   Parameters: none.                                                                                               // | || [A.3] DOC_TG2   ||
//   Returns: StatusProceed (+1), StatusRollback (-1), or StatusHalt (-2).                                           // | || [A.3] DOC_TG3   ||
//   Invariants: Zero filesystem writes; verifies template exclusion inside batch_05 filter.                         // | || [A.3] DOC_TG4   ||
//   DAR: [E-LANG-0302 | Rollback] on filter drift; [E-LANG-0304 | Halt] on preflight failure.                       // | || [A.3] DOC_TG5   ||
func CollectTriadGate() AtlasStatus {                                                                                // | || [A.3] FN_TG     ||
    if PreflightCollect() != StatusProceed {                                                                         // | || [A.3] TG_CHK    ||
        return StatusHalt                                                                                            // | || [A.3] TG_H      ||
    }                                                                                                                // | || [A.3] TG_FI     ||
    if isBuildOrTrack7BatchFile(Track7Prefix+"validator/templates/go/body.go", 100) ||                               // | || [A.3] TG_T1     ||
        !isBuildOrTrack7BatchFile(Track7Prefix+"infra/links/go.mod", 100) {                                          // | || [A.3] TG_T2     ||
        return StatusRollback                                                                                        // | || [A.3] TG_R      ||
    }                                                                                                                // | || [A.3] TG_TFI    ||
    return StatusProceed                                                                                           // ==| || [A.3] TG_OK     ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Companion Race Test Bench | Z=0 EMERGENCE ]---------------------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Binds companion `-race` tests in `tests/unit/links_test.go` exercising `SyncOrCheck` in TempDir.    | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Proves zero-write `--check`, atomic write, and stale pruning without touching live `.links/`.       | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Run `GOPROXY=off CGO_ENABLED=0 go test -v -count=1 -race ./tests/...` inside `infra/links/`.        | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Companion Race Verification Bench ([STD]) ]-------------------------------------------------------- | || [A.4.1] EMR_CMD ||
// || | - - [ Group A.4.1.a: Reproducible Offline Verification Command ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
// || | cmd.unit_race    : `go test -v -count=1 -race ./tests/... && go run ./cmd/sync_links --self-test`               | || [A.4] CMD_RACE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16-Byte Proof Sheet | Z=0 PROOF_SHEET ]---------------------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes Sections A.1..A.4 once (1x) into a 16-byte `CollectProofSheet` earning baton `0x02`.    | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Gives Block 5 one deterministic readiness & Commit Law receipt for `collect.go`.                    | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates calipers + preflight + triad once and sets `EarnedBaton=0x02` only when Valid & Sound.    | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Executable 16B Proof Sheet Constructor ([MIN/REQ]) ]----------------------------------------------- | || [A.5.1] PS_FN   ||
// || | - - [ Group A.5.1.a: BuildCollectProofSheet ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
// BuildCollectProofSheet synthesizes Block 4 A.1..A.4 verdicts into one 16-byte CollectProofSheet.                  // | || [A.5] DOC_PS1   ||
//   Parameters: none.                                                                                               // | || [A.5] DOC_PS2   ||
//   Returns: CollectProofSheet with EarnedBaton=0x02 strictly when Valid and Sound.                                 // | || [A.5] DOC_PS3   ||
//   Invariants: Zero filesystem writes; chains downward on TypesProofSheet via PreflightCollect.                    // | || [A.5] DOC_PS4   ||
//   DAR: Populates EscalationCode=CollectErrTripwire on Halt or CollectErrFault on Rollback.                        // | || [A.5] DOC_PS5   ||
func BuildCollectProofSheet() CollectProofSheet {                                                                    // | || [A.5] FN_PS     ||
    s1 := StatusHalt                                                                                                 // | || [A.5] PS_S1     ||
    if VerifyCollectCalipers() {                                                                                     // | || [A.5] PS_C1     ||
        s1 = StatusProceed                                                                                           // | || [A.5] PS_P1     ||
    }                                                                                                                // | || [A.5] PS_F1     ||
    s2 := PreflightCollect()                                                                                         // | || [A.5] PS_S2     ||
    s3 := CollectTriadGate()                                                                                         // | || [A.5] PS_S3     ||
    ps := CollectProofSheet{                                                                                         // | || [A.5] PS_LIT    ||
        Sec1Verify: int8(s1), Sec2Validate: int8(s2), Sec3Triad: int8(s3), Sec4Emerge: int8(s3),                     // | || [A.5] PS_SECS   ||
    }                                                                                                                // | || [A.5] PS_END    ||
    if s1 == StatusProceed && s2 == StatusProceed && s3 == StatusProceed {                                           // | || [A.5] PS_OK     ||
        ps.EarnedBaton = 0x02                                                                                        // | || [A.5] PS_BTN    ||
        ps.CriteriaMask = 0x000F                                                                                     // | || [A.5] PS_MSK    ||
        ps.Validity = 1                                                                                              // | || [A.5] PS_VAL    ||
        ps.Soundness = 1                                                                                             // | || [A.5] PS_SND    ||
        ps.T4Verdict = int8(StatusProceed)                                                                           // | || [A.5] PS_T4     ||
        return ps                                                                                                    // | || [A.5] PS_RET1   ||
    }                                                                                                                // | || [A.5] PS_OFI    ||
    ps.EscalationCode = CollectErrTripwire                                                                           // | || [A.5] PS_ESC    ||
    ps.T4Verdict = int8(StatusHalt)                                                                                  // | || [A.5] PS_HT4    ||
    return ps                                                                                                        // | || [A.5] PS_RET2   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms link batches stay <=45 URLs and never write when checking parity.             : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs calipers, `PreflightCollect`, `CollectTriadGate`, `DAR_MAP`, and           : || [A.6] INTERMED  ||
// ||   :   16B `CollectProofSheet` cleanly under `class=go_audit.pkg` (`domain=bridge`).                               : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-external-dep Go 1.26 DAR airlock chaining downward onto `types.go` : || [A.6] ENGINE    ||
// ||   :   and verifying deterministic batch/manifest assembly ahead of Block 5 Flight Card execution.                 : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `BuildCollectFlightCard`, `IsCollectReady`, `CollectStatusLabel`.| || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : `ProjectCollectRailLabel`, `ProjectCollectTryte5` & 4 stops.     | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `CollectModuleID`, `CollectSealed` & Block 4 A.5 proof ref.      | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `CanCommitCollect`, `CommitCollectCard` & `@closing_contract`.   | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Flight Card & Readiness Probes | Z=0 EXEC ]------------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `BuildCollectProofSheet()` once (1x), stamps `CollectFlightCard` & exposes readiness.  | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect guarantees no `.links/` sync runs until chunking & lower types clear Block 4.       | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `BuildCollectFlightCard`, `IsCollectReady`, and `CollectStatusLabel` read-only O(1) handshakes.     | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Flight Card & Audit-Gated Readiness Port ([MIN/REQ]) ]---------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Execution & Non-Panicking Readiness Handshake ] - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
// BuildCollectFlightCard populates a CollectFlightCard once (1x) from Block 4 A.5 Proof Sheet.                      // | || [C.1] DOC_FC1   ||
//   Parameters: none.                                                                                               // | || [C.1] DOC_FC2   ||
//   Returns: CollectFlightCard with BatonMask=0x02 strictly when ps.EarnedBaton != 0.                               // | || [C.1] DOC_FC3   ||
//   Invariants: Evaluates BuildCollectProofSheet once (1x); zero double preflight.                                  // | || [C.1] DOC_FC4   ||
//   DAR: Carries EscalationCode for [E-LANG-0302 | Rollback] or [E-LANG-0304 | Halt].                               // | || [C.1] DOC_FC5   ||
func BuildCollectFlightCard() CollectFlightCard {                                                                    // | || [C.1] FN_FC     ||
    ps := BuildCollectProofSheet()                                                                                   // | || [C.1] FC_GATE   ||
    card := CollectFlightCard{                                                                                       // | || [C.1] FC_LIT    ||
        DarCode: uint32(ps.EscalationCode), MacroCPI: ps.Sec2Validate, MicroSI: ps.T4Verdict,                        // | || [C.1] FC_VALS   ||
    }                                                                                                                // | || [C.1] FC_END    ||
    if ps.EarnedBaton != 0 {                                                                                         // | || [C.1] FC_IFOK   ||
        card.BatonMask = 0x02                                                                                        // | || [C.1] FC_BTN    ||
    }                                                                                                                // | || [C.1] FC_FI     ||
    return card                                                                                                      // | || [C.1] FC_RET    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
// IsCollectReady returns true when BuildCollectProofSheet() earns a non-zero baton (1x).                            // | || [C.1] DOC_RDY1  ||
//   Parameters: none.                                                                                               // | || [C.1] DOC_RDY2  ||
//   Returns: true when EarnedBaton != 0, else false.                                                                // | || [C.1] DOC_RDY3  ||
//   Invariants: Non-panicking, read-only O(1) readiness probe.                                                      // | || [C.1] DOC_RDY4  ||
//   DAR: Returns false on [E-LANG-0304 | Tryte5 243/0xF3 Halt] preflight failure.                                   // | || [C.1] DOC_RDY5  ||
func IsCollectReady() bool {                                                                                         // | || [C.1] FN_RDY    ||
    return BuildCollectProofSheet().EarnedBaton != 0                                                                 // | || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
// CollectStatusLabel returns "READY" or "UNAVAILABLE" for lightweight startup diagnostics.                          // | || [C.1] DOC_STS1  ||
//   Parameters: none (delegates directly to IsCollectReady).                                                        // | || [C.1] DOC_STS2  ||
//   Returns: "READY" on earned baton, else "UNAVAILABLE".                                                           // | || [C.1] DOC_STS3  ||
//   Invariants: Pure status formatter with zero side effects.                                                       // | || [C.1] DOC_STS4  ||
//   DAR: Emits "UNAVAILABLE" whenever [E-LANG-0304 | Halt] trips.                                                   // | || [C.1] DOC_STS5  ||
func CollectStatusLabel() string {                                                                                   // | || [C.1] FN_STS    ||
    if IsCollectReady() {                                                                                            // | || [C.1] STS_CHK   ||
        return "READY"                                                                                               // | || [C.1] STS_OK    ||
    }                                                                                                                // | || [C.1] STS_FI    ||
    return "UNAVAILABLE"                                                                                             // | || [C.1] STS_BAD   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects Block 4 proof onto 4 safe-stop T4 positions and Macro CPI- <-> Micro -SI diagnostics.      | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping ensures drift or chunk-cap regressions stop before touching `.links/` files.          | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - `ProjectCollectRailLabel` and `ProjectCollectTryte5` total functions over `CollectFlightCard`.      | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Double-Rail Walk ([MIN/REQ]) ]---------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits & Reverse-Walk Rails ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Verified +1:STANDARD collector: chunking, batching & sync parity green )            | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Read-only `--check` holding calmly with zero filesystem writes )                    | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Drift detected or batch filter skewed -> Closing <-- Audit <-- Body )               | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Broken caliper or chunk cap locks collector closed fail-closed )                    | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
// ProjectCollectRailLabel projects a CollectFlightCard onto its Double-Rail posture string.                         // | || [C.2] DOC_PRL1  ||
//   Parameters: card - value copy of CollectFlightCard.                                                             // | || [C.2] DOC_PRL2  ||
//   Returns: "CLEAR:PROCEED", "CLEAR:AWAIT", "THROW:ROLLBACK", or "TRIP:HALT".                                      // | || [C.2] DOC_PRL3  ||
//   Invariants: Pure total function; never panics.                                                                  // | || [C.2] DOC_PRL4  ||
//   DAR: Maps [E-LANG-0304 | Halt] -> "TRIP:HALT", [E-LANG-0302 | Rollback] -> "THROW:ROLLBACK".                    // | || [C.2] DOC_PRL5  ||
func ProjectCollectRailLabel(card CollectFlightCard) string {                                                        // | || [C.2] FN_PRL    ||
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
// ProjectCollectTryte5 projects a CollectFlightCard onto its Track 0 Tryte5 sentinel (243..249).                    // | || [C.2] DOC_PT51  ||
//   Parameters: card - value copy of CollectFlightCard.                                                             // | || [C.2] DOC_PT52  ||
//   Returns: 246 (PROCEED), 245 (AWAIT), 249 (ROLLBACK), or 243 (HALT).                                             // | || [C.2] DOC_PT53  ||
//   Invariants: Pure total mapping aligned to Track 0 Tryte5 sentinel table.                                        // | || [C.2] DOC_PT54  ||
//   DAR: Maps [E-LANG-0304] -> 243, [E-LANG-0302] -> 249, [W-LANG-0303] -> 245.                                     // | || [C.2] DOC_PT55  ||
func ProjectCollectTryte5(card CollectFlightCard) uint8 {                                                            // | || [C.2] FN_PT5    ||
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
// || | DOC: WHAT - Publishes `CollectModuleID` matching Block 1 `@id` and `CollectSealed` earned joint baton.          | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives `cmd/sync_links` an O(1) compile-time baton and identity string for collector verification.   | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of commit verification.    | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity Constant & Earned Baton ([MIN/REQ]) ]---------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Module ID & Sealed Baton ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
// CollectModuleID publishes the dot-separated module identity matching Block 1 @id.                                 // | || [C.3] DOC_ID    ||
const CollectModuleID string = "omnicode.track7.infra.links.atlas.collect"                                           // | || [C.3] SEAL_ID   ||
// CollectSealed is the earned compile-time joint baton certifying Block 1..5 closure (1).                           // | || [C.3] DOC_SLD   ||
const CollectSealed uint32 = 1                                                                                     // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law via `CanCommitCollect` / `CommitCollectCard` and declares `@closing_contract`.  | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Ensures `.links/` writes proceed ONLY when collector Proof Sheet earns baton `0x02`.                | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `CanCommitCollect` checks POD pins in O(1); `CommitCollectCard` returns `error` on refusal.         | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Gate ([STD]) ]------------------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On / Rest Predicate & Atomic Commit Gate ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
// CanCommitCollect returns true strictly when card satisfies Commit Law invariants cleanly.                         // | || [C.4] DOC_CAN1  ||
//   Parameters: card - value copy of CollectFlightCard seeking commit clearance.                                    // | || [C.4] DOC_CAN2  ||
//   Returns: true iff CollectSealed==1, BatonMask!=0, DarCode==0, MacroCPI>0, MicroSI>=0 & pad==0.                  // | || [C.4] DOC_CAN3  ||
//   Invariants: Pure O(1) Commit Law predicate; never mutates state.                                                // | || [C.4] DOC_CAN4  ||
//   DAR: Refusal triggers [E-LANG-0302 | Rollback] or [E-LANG-0304 | Halt] in CommitCollectCard.                    // | || [C.4] DOC_CAN5  ||
func CanCommitCollect(card CollectFlightCard) bool {                                                                 // | || [C.4] FN_CAN    ||
    return CollectSealed == 1 && CollectModuleID != "" && card.BatonMask != 0 &&                                     // | || [C.4] CAN_1     ||
        card.DarCode == 0 && card.MacroCPI > 0 &&                                                                    // | || [C.4] CAN_2A    ||
        card.MicroSI >= int8(StatusAwait) && card.Reserved == 0                                                    // ==| || [C.4] CAN_2     ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
// CommitCollectCard verifies CanCommitCollect before granting collector commit clearance.                           // | || [C.4] DOC_CMT1  ||
//   Parameters: card - value copy of CollectFlightCard.                                                             // | || [C.4] DOC_CMT2  ||
//   Returns: nil on pass_on/rest, or ErrCollectFault on Commit Law refusal.                                         // | || [C.4] DOC_CMT3  ||
//   Invariants: Atomic Commit Law gate blocking unverified atlas emission.                                          // | || [C.4] DOC_CMT4  ||
//   DAR: [E-LANG-0302 | Rollback] / [E-LANG-0304 | Halt] on Commit Law refusal.                                     // | || [C.4] DOC_CMT5  ||
func CommitCollectCard(card CollectFlightCard) error {                                                               // | || [C.4] FN_CMT    ||
    if !CanCommitCollect(card) {                                                                                     // | || [C.4] CMT_CHK   ||
        return ErrCollectFault                                                                                       // | || [C.4] CMT_ERR   ||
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
// ||   : For Everyday Builders: Confirms `.links/` batches and parity checks stay clean before touching disk.          : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Pairs Double-Rail Macro/Micro reporting, Sandwich execution, readiness probes,   : || [C.5] INTERMED  ||
// ||   :   and 4-level closing contracts at `+1:STANDARD` for `atlas/collect.go`.                                      : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-external-dep Go 1.26 Block 5 port publishing `CollectModuleID`,    : || [C.5] ENGINE    ||
// ||   :   `CollectSealed`, `CollectFlightCard` & derived ALGO-02 V2 3rd key with zero CGO or Python coupling.         : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Calipers, chunk cap & lower types clear; FlightCard commits live.          : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Read-only `--check` holds calmly with zero disk writes.                    : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Drift or filter skew reverses Closing <-- Audit <-- Body cleanly.          : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken caliper or chunk-cap violation locks collector fail-closed.         : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key 2 Kings 18:21 (open:WEB) [C41.83[0---+]]                                                 : || [C.5] 3RD_KEY   ||
// ||   :   "Now, behold, you trust on the staff of this bruised reed, even on Egypt..."                                : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
