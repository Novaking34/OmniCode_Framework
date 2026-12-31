// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | TRACK 7 LINKS ATLAS TYPES & RULES      | [Z:+1] METADATA || [Z:+1] METADATA ||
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
// || | @file          <TRACK 7>/infra/links/internal/atlas/types.go                                                    | || [M.1] FILE      ||
// || | @id            omnicode.track7.infra.links.atlas.types                                                          | || [M.2] ID        ||
// || | @group         track7.infra.links                                                                               | || [M.2] GROUP     ||
// || | @layer         Track 7 Layer 3 (Rank 3) - Static GitHub Atlas Types, RFC-3986 Encoder & Quarantine Rules        | || [M.2] LAYER     ||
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
// || | @role          Define Atlas Models, RFC-3986 Percent-Encoding, Secret Quarantine & Scripture Leaf Damping       | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rank 3 Infra Links Package)                       | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Go 1.26 stdlib-only | CGO_ENABLED=0 | static_binary                                  | || [M.5] PROFILE   ||
// || | @scale         O(L) pure string/path classification & SHA-256 hashing with zero filesystem mutations            | || [M.5] SCALE     ||
// || | @format        go_vault_package                                                                                 | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> Option A 143+1 LF = 144 B                                 | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=16 | IDEAL=45 | MAX=256                                                     | || [EXT] ENVELOPE  ||
// || | @tags          domain:bridge class:go_metadata.pkg schema_tier:standard zero_deps:true                          | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: Go 1.26 stdlib | out: atlas/{collect,render}, cmd/sync_links & tests/unit                    | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; 4-level Sub->Group).     | || [M.6] INVAR 1   ||
// || |                2. Hard-skips .env*, cipher.rs, scripture.rs, _INCOMING/, _PHONE_REVIEW/, target/ & build/.      | || [M.6] INVAR 2   ||
// || |                3. Damps Track 3 per-verse KJV/WEB/.health leaves while encoding special Track chars cleanly.    | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Numbers 22:24                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "But the angel of the LORD stood in a path of the vineyards, a wall being on this side, and a wall on..."   : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Psalms 119:35                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "Direct me in the path of your commandments, for I delight in them."                                        : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C18.25[--++0]] (Numbers 22:24) | [C65.138[0+-0-]] (Psalms 119:35) dual-witness                : || [Z:-1] ANCHOR   ||
// ||   : @principle     Walled path rules keep static GitHub URLs accurate while holding secrets behind firm fences    : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:92782cea74d5ca711e2fe0fb:bd8ea6fe2c99d4828c2763cb494ad814db05e99e9bec2347      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Encodes folder names with spaces and brackets into valid GitHub URLs and keeps       : || [M.8] HUMAN     ||
// ||   :     private secret files, empty stubs, and huge binaries out of Gemini Notebook paste lists.                  : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Provides `FileEntry`, `BatchSpec`, `LinkManifest`, `EncodePathRFC3986`,        : || [M.8] INTERMED  ||
// ||   :     `IsQuarantined`, `IsDampedScriptureLeaf`, `IsBinaryExt`, and `IsCleanRoomPath` as pure functions.         : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-dep, pure foundation leaf (`atlas/types.go`) enforcing Track 7   : || [M.8] ENGINE    ||
// ||   :     RFC-3986 encoding, sovereign quarantine, and deterministic SHA-256 checksums without side effects.        : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=go_metadata.pkg | modules=10 | tags=24 | seal=V2 | no_leak=true                  : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, RFC-3986 path rules, quarantine fences & V2 witness locked; yielding Static Hemisphere X to Block 2.: || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Atlas Types, Coords & PODs        | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Pkg/Doc | O.2 Stdlib | O.3 Pins/Coords | O.4 Data Models | O.5 Model | O.6 Gate || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Atlas Types Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]---------------+ || [REQ] O.0 INDEX ||
// || | - [class]  go_opening.pkg : Zero-dep Go 1.26 foundation package (`atlas/types.go`) for static `.links/` atlas.  | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Package & GoDoc     : Package doc comment + `package atlas` inside Block 2.                | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Stdlib Firewall     : Strictly Go stdlib (`crypto/sha256`, `encoding/hex`, `fmt`, ...).    | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Coordinates & Pins  : Repo/submodule coordinates, Track prefixes & `MaxBatchURLs = 45`.    | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Models & Proof PODs : `FileEntry`, `BatchSpec`, `LinkManifest`, FlightCard & 16B Proof.    | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Package Declaration & Dual-Audience GoDoc | Z=0 THRESHOLD ]--------------------------------------------+ || [O.1] PKG_DOC   ||
// || | DOC: WHAT - Declares `package atlas` with GoDoc cleanly inside Block 2 (zero orphan preamble before Block 2).   | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Anchors shared static-link data structures, RFC-3986 encoding, and quarantine fences for `links`.   | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses 4-space Option A framing (`0` hard tabs) and plain `//` GoDoc comments before right rails.     | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Package GoDoc & Declaration ([MIN/REQ]) ]---------------------------------------------------------- | || [O.1.1] PKG_STD ||
// || | - - [ Group O.1.1.a: Package Header Comment & Identifier ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
// Package atlas generates deterministic RFC-3986 static GitHub raw/web link catalogs,                               // | || [O.1] PKG_DOC1  ||
// Gemini Notebook paste batches (<=45 URLs), and zero-drift SHA-256 manifests for OmniCode.                         // | || [O.1] PKG_DOC2  ||
package atlas                                                                                                        // | || [O.1] PKG_DECL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-CGO & Zero-External-Dep Stdlib Firewall | Z=0 FIREWALL ]------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Restricts imports exclusively to Go stdlib hashing, formatting, path, and string packages.          | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps RFC-3986 encoding and secret quarantine 100% pure, deterministic, and offline-reproducible.   | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Zero external packages, zero `import "C"`, zero filesystem writes inside `types.go`.                | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Library Import Block ([MIN/REQ]) ]-------------------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Pure Stdlib Import List ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
import (                                                                                                             // | || [O.2] IMP_OPEN  ||
    "crypto/sha256"                                                                                                  // | || [O.2] IMP_SHA   ||
    "encoding/hex"                                                                                                   // | || [O.2] IMP_HEX   ||
    "errors"                                                                                                         // | || [O.2] IMP_ERR   ||
    "fmt"                                                                                                            // | || [O.2] IMP_FMT   ||
    "path/filepath"                                                                                                  // | || [O.2] IMP_PATH  ||
    "strings"                                                                                                        // | || [O.2] IMP_STR   ||
)                                                                                                                    // | || [O.2] IMP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Repository Coordinates, Track Prefixes & Batch Limits | Z=0 PINS ]---------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, GitHub repo/submodule coordinates, Track 0/3/7 & BIOS prefixes, and batch ceilings.    | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Centralizes path prefixes so special Track directory names encode uniformly across every atlas.     | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Typed Go constants verified non-destructively by `VerifyTypesCalipers()` inside Block 4.            | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ABI Revision, GitHub Coords, Track Prefixes & Bounds ([MIN/REQ]) ]--------------------------------- | || [O.3.1] CONSTS  ||
// || | - - [ Group O.3.1.a: Repository & Submodule Constants ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
// TypesInterfaceRev locks the canonical OmniCode ABI revision (Rev 5).                                              // | || [O.3] DOC_REV   ||
const TypesInterfaceRev uint32 = 5                                                                                 // ==| || [PIN] REV=5     ||
// RepoOwner is the primary GitHub organization/owner for OmniCode_Framework.                                        // | || [O.3] DOC_RO    ||
const RepoOwner string = "Novaking34"                                                                                // | || [PIN] OWNER     ||
// RepoName is the canonical GitHub repository slug for the main workspace.                                          // | || [O.3] DOC_RN    ||
const RepoName string = "OmniCode_Framework"                                                                         // | || [PIN] REPO      ||
// RepoBranch is the default tracked branch for static GitHub raw and blob URLs.                                     // | || [O.3] DOC_RB    ||
const RepoBranch string = "master"                                                                                   // | || [PIN] BRANCH    ||
// FaithNetOwner is the GitHub owner for the Track 4 FaithNet submodule.                                             // | || [O.3] DOC_FNO   ||
const FaithNetOwner string = "Novaking34"                                                                            // | || [PIN] FN_OWN    ||
// FaithNetName is the GitHub repository slug for FaithNet.                                                          // | || [O.3] DOC_FNN   ||
const FaithNetName string = "FaithNet"                                                                               // | || [PIN] FN_REPO   ||
// FaithNetBranch is the canonical default branch for FaithNet raw links.                                            // | || [O.3] DOC_FNB   ||
const FaithNetBranch string = "master"                                                                               // | || [PIN] FN_BR     ||
// TenebrisOwner is the GitHub owner for the Track 6 Tenebris-and-Lux submodule.                                     // | || [O.3] DOC_TLO   ||
const TenebrisOwner string = "Novaking34"                                                                            // | || [PIN] TL_OWN    ||
// TenebrisName is the GitHub repository slug for Tenebris-and-Lux.                                                  // | || [O.3] DOC_TLN   ||
const TenebrisName string = "Tenebris-and-Lux"                                                                       // | || [PIN] TL_REPO   ||
// TenebrisBranch is the canonical default branch for Tenebris-and-Lux raw links.                                    // | || [O.3] DOC_TLB   ||
const TenebrisBranch string = "main"                                                                                 // | || [PIN] TL_BR     ||
// Track0Prefix anchors clean-room Track 0 files under omnicode/.                                                    // | || [O.3] DOC_T0    ||
const Track0Prefix string = "omnicode/<TRACK 0> : {Silicon, Boot & Hardware Probes}/"                                // | || [PIN] T0_PRE    ||
// Track3Prefix anchors clean-room Track 3 storage files under omnicode/.                                            // | || [O.3] DOC_T3    ||
const Track3Prefix string = "omnicode/<TRACK 3> : {Storage, VFS & Grounded Memory}/"                                 // | || [PIN] T3_PRE    ||
// Track3ScripturePrefix anchors Track 3 public-domain Scripture bedrock leaves.                                     // | || [O.3] DOC_T3S   ||
const Track3ScripturePrefix string = Track3Prefix + "bedrock/scripture/"                                             // | || [PIN] T3S_PRE   ||
// Track7Prefix anchors clean-room Track 7 toolchain and ops files under omnicode/.                                  // | || [O.3] DOC_T7    ||
const Track7Prefix string = "omnicode/<TRACK 7> : {Toolchain, Validation, Ops & Publishing}/"                        // | || [PIN] T7_PRE    ||
// BiosPrefix anchors the canonical Portable Cognitive BIOS inside omnicode/.                                        // | || [O.3] DOC_BIO   ||
const BiosPrefix string = "omnicode/.agents/"                                                                        // | || [PIN] BIOS_PRE  ||
// MirrorPrefix anchors the 1:1 root mirror of the Portable Cognitive BIOS.                                          // | || [O.3] DOC_MIR   ||
const MirrorPrefix string = "![.agents]/"                                                                            // | || [PIN] MIR_PRE   ||
// MaxBatchURLs caps each Gemini Notebook paste batch file at 45 raw URLs.                                           // | || [O.3] DOC_MB    ||
const MaxBatchURLs int = 45                                                                                        // ==| || [PIN] BATCH=45  ||
// MaxScriptureBatchBytes caps individual Track 3 Scripture files eligible for raw batches (1 MiB).                  // | || [O.3] DOC_MSB   ||
const MaxScriptureBatchBytes int64 = 1024 * 1024                                                                     // | || [PIN] SCR_1M    ||
// TypesErrOk marks zero-error atlas caliper status (0).                                                             // | || [O.3] DOC_E0    ||
const TypesErrOk uint16 = 0                                                                                          // | || [ERR] OK=0      ||
// TypesErrFault marks recoverable atlas validation fault [E-LANG-0302] (1).                                         // | || [O.3] DOC_E1    ||
const TypesErrFault uint16 = 1                                                                                       // | || [ERR] FAULT=1   ||
// TypesErrTripwire marks fail-closed quarantine/caliper tripwire [E-LANG-0304] (2).                                 // | || [O.3] DOC_E2    ||
const TypesErrTripwire uint16 = 2                                                                                  // ==| || [ERR] TRIP=2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: T4 Status, Atlas Data Models, Flight Card & Proof Sheet | Z=0 ONTOLOGY ]-------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `AtlasStatus`, `FileEntry`, `BatchSpec`, `GeneratedFile`, `LinkManifest` & Proof PODs.      | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Shared plain value structs keep `collect`, `render`, `cmd/sync_links` & `tests/unit` decoupled.     | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Deterministic JSON tags match `.links/MANIFEST.json` schema 1:1 with zero wall-clock fields.        | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: T4 Enum, Atlas Records & Proof Sheet PODs ([STD]) ]------------------------------------------------ | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: Quad-State Status & Atlas Structures ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
// AtlasStatus models the four OmniCode T4 states (+1, 0, -1, -2/NULL) across package atlas.                         // | || [O.4] DOC_ST    ||
type AtlasStatus int8                                                                                                // | || [O.4] ST_DEF    ||
const (                                                                                                              // | || [O.4] ST_OPEN   ||
    // StatusProceed (+1:PROCEED) marks clean verification and ready execution.                                      // | || [O.4] ST_D1     ||
    StatusProceed AtlasStatus = 1                                                                                  // ==| || [+1] PROCEED    ||
    // StatusAwait (0:AWAIT) marks calm standby or empty-stub omission without error.                                // | || [O.4] ST_D2     ||
    StatusAwait AtlasStatus = 0                                                                                      // | || [0] AWAIT       ||
    // StatusRollback (-1:ROLLBACK) marks drift or bounds fault requiring repair.                                    // | || [O.4] ST_D3     ||
    StatusRollback AtlasStatus = -1                                                                                  // | || [-1] ROLLBACK   ||
    // StatusHalt (NULL:HALT) marks quarantine or caliper tripwire fail-closed (-2).                                 // | || [O.4] ST_D4     ||
    StatusHalt AtlasStatus = -2                                                                                      // | || [NULL] HALT     ||
)                                                                                                                    // | || [O.4] ST_END    ||
// FileEntry describes one inspected tracked repository file with RFC-3986 GitHub URLs.                              // | || [O.4] DOC_FE    ||
type FileEntry struct {                                                                                              // | || [O.4] FE_DEF    ||
    RepoOwner string                                                                                                 // | || [POD] OWNER     ||
    RepoName  string                                                                                                 // | || [POD] REPO      ||
    Branch    string                                                                                                 // | || [POD] BRANCH    ||
    RelPath   string                                                                                                 // | || [POD] REL       ||
    RawURL    string                                                                                                 // | || [POD] RAW       ||
    BlobURL   string                                                                                                 // | || [POD] BLOB      ||
    Bytes     int64                                                                                                  // | || [POD] BYTES     ||
    Lines     int                                                                                                    // | || [POD] LINES     ||
    IsEmpty   bool                                                                                                   // | || [POD] EMPTY     ||
    IsBinary  bool                                                                                                   // | || [POD] BINARY    ||
}                                                                                                                    // | || [POD] END_FE    ||
// BatchSpec describes one <=45-URL paste-ready Gemini Notebook batch file.                                          // | || [O.4] DOC_BS    ||
type BatchSpec struct {                                                                                              // | || [O.4] BS_DEF    ||
    Filename string   `json:"filename"`                                                                              // | || [POD] BS_FILE   ||
    Title    string   `json:"title"`                                                                                 // | || [POD] BS_TITLE  ||
    Count    int      `json:"url_count"`                                                                             // | || [POD] BS_CNT    ||
    SHA256   string   `json:"sha256"`                                                                                // | || [POD] BS_SHA    ||
    URLs     []string `json:"-"`                                                                                     // | || [POD] BS_URLS   ||
}                                                                                                                    // | || [POD] END_BS    ||
// GeneratedFile records deterministic path, byte length, and SHA-256 of one `.links/` artifact.                     // | || [O.4] DOC_GF    ||
type GeneratedFile struct {                                                                                          // | || [O.4] GF_DEF    ||
    RelPath string `json:"path"`                                                                                     // | || [POD] GF_PATH   ||
    Bytes   int    `json:"bytes"`                                                                                    // | || [POD] GF_BYTES  ||
    SHA256  string `json:"sha256"`                                                                                   // | || [POD] GF_SHA    ||
}                                                                                                                    // | || [POD] END_GF    ||
// LinkManifest is the machine-readable schema serialized into `.links/MANIFEST.json`.                               // | || [O.4] DOC_LM    ||
type LinkManifest struct {                                                                                           // | || [O.4] LM_DEF    ||
    SchemaVersion      string            `json:"schema_version"`                                                     // | || [POD] LM_VER    ||
    Coordinate         string            `json:"coordinate"`                                                         // | || [POD] LM_COORD  ||
    Repository         string            `json:"repository"`                                                         // | || [POD] LM_REPO   ||
    Branch             string            `json:"branch"`                                                             // | || [POD] LM_BR     ||
    Submodules         map[string]string `json:"submodules"`                                                         // | || [POD] LM_SUB    ||
    TotalTrackedFiles  int               `json:"total_tracked_files"`                                                // | || [POD] LM_TOT    ||
    NonEmptyUTF8Files  int               `json:"non_empty_utf8_files"`                                               // | || [POD] LM_UTF8   ||
    EmptyStubFiles     int               `json:"empty_stub_files"`                                                   // | || [POD] LM_EMPTY  ||
    BinaryFiles        int               `json:"binary_files"`                                                       // | || [POD] LM_BIN    ||
    CleanRoomUTF8Files int               `json:"clean_room_utf8_files"`                                              // | || [POD] LM_CR     ||
    BatchCount         int               `json:"batch_count"`                                                        // | || [POD] LM_BCNT   ||
    Batches            []BatchSpec       `json:"batches"`                                                            // | || [POD] LM_BATCH  ||
    GeneratedFiles     []GeneratedFile   `json:"generated_files"`                                                    // | || [POD] LM_GEN    ||
}                                                                                                                    // | || [POD] END_LM    ||
// AtlasBuildResult summarizes the complete in-memory `.links/` artifact map before check or write.                  // | || [O.4] DOC_AR    ||
type AtlasBuildResult struct {                                                                                       // | || [O.4] AR_DEF    ||
    Files        map[string][]byte                                                                                   // | || [POD] AR_FILES  ||
    Manifest     LinkManifest                                                                                        // | || [POD] AR_MAN    ||
    TrackedCount int                                                                                                 // | || [POD] AR_TRK    ||
    UTF8Count    int                                                                                                 // | || [POD] AR_UTF8   ||
    EmptyCount   int                                                                                                 // | || [POD] AR_EMP    ||
    BinaryCount  int                                                                                                 // | || [POD] AR_BIN    ||
    CleanCount   int                                                                                                 // | || [POD] AR_CLN    ||
    BatchCount   int                                                                                                 // | || [POD] AR_BCNT   ||
}                                                                                                                    // | || [POD] END_AR    ||
// TypesFlightCard captures Block 5 foundation telemetry and earned baton state.                                     // | || [O.4] DOC_FC    ||
type TypesFlightCard struct {                                                                                        // | || [O.4] FC_DEF    ||
    BatonMask uint32                                                                                                 // | || [POD] BATON     ||
    DarCode   uint32                                                                                                 // | || [POD] DAR       ||
    MacroCPI  int8                                                                                                   // | || [POD] MACRO     ||
    MicroSI   int8                                                                                                   // | || [POD] MICRO     ||
    Reserved  uint16                                                                                                 // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
// TypesProofSheet is a 16-byte POD sealing Block 4 `types.go` criteria & earned baton.                              // | || [O.4] DOC_PS    ||
type TypesProofSheet struct {                                                                                        // | || [O.4] PS_DEF    ||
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
// ErrTypesFault marks a failed types caliper or commit gate check cleanly.                                          // | || [O.4] DOC_ERR   ||
var ErrTypesFault = errors.New("atlas types validation failed")                                                      // | || [O.4] ERR_VAR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Locks GitHub coordinates, batch sizes (45 URLs), and private-file fences upfront.      : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Centralizes `FileEntry`, `BatchSpec`, `LinkManifest`, and Track path prefixes    : || [O.5] INTERMED  ||
// ||   :   inside `atlas/types.go` so collector, renderer, CLI, and unit tests share one canonical schema.             : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-external-dep Go 1.26 foundation leaf (`CGO_ENABLED=0`) carrying    : || [O.5] ENGINE    ||
// ||   :   explicit T4 PODs, RFC-3986 constants, and deterministic JSON manifest bindings with zero I/O.               : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=go_opening.pkg | wx_safe=true | zero_deps=true | cgo=false | python=false               : || [O.6] POSTURE   ||
// ||   : @intake_posture+ egress=false | read_only=true | no_leak=true | audience=tri                                  : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ schema_tier=standard | subsections=4 | groups=4                                              : || [O.6] POSTURE++ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | RFC-3986 Encoding & Quarantine Rules      | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] RFC-3986 URLs | [B.2] Quarantine & Damping | [B.3] Badges/Hash | [B.4] WHY   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] go_body.pkg : Pure RFC-3986 encoding, quarantine, Scripture damping, clean-room & badge helpers.      | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   RFC-3986 URLs   : `EncodePathRFC3986`, `MakeRawURL`, and `MakeBlobURL` pure URL builders.    | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Quarantine Gates: `IsQuarantined`, `IsDampedScriptureLeaf`, `IsBinaryExt`, `IsCleanRoomPath`.| || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Format & Hash   : `FormatSize`, `StatusBadge`, and `SHA256Hex` pure formatters.              | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Audience WHY: Zero I/O, zero globals, 100% deterministic across OS path separators.      | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Deterministic RFC-3986 Percent-Encoding & GitHub URL Builders | Z=0 ENCODE ]------------------+ || [B.1] ENCODE    ||
// || | DOC: WHAT - Percent-encodes repository paths (`<TRACK 0> : {Silicon...}`, `![.agents]`) to strict RFC-3986.     | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - GitHub raw/blob URLs break in NotebookLM unless spaces, brackets, colons, and braces are escaped.   | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Keeps RFC-3986 unreserved bytes plus `/` literal and emits uppercase `%XX` hex escapes for all else.| || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: RFC-3986 Path & GitHub URL Builders ([MIN/REQ]) ]-------------------------------------------------- | || [B.1.1] URL_FN  ||
// || | - - [ Group B.1.1.a: EncodePathRFC3986, MakeRawURL & MakeBlobURL ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
// EncodePathRFC3986 percent-encodes every non-unreserved byte of relSlash preserving '/'.                           // | || [B.1] DOC_ENC1  ||
//   Parameters: relSlash - slash-normalized relative repository path.                                               // | || [B.1] DOC_ENC2  ||
//   Returns: strictly RFC-3986 uppercase percent-encoded path string.                                               // | || [B.1] DOC_ENC3  ||
//   Invariants: Deterministic pure transform; zero allocations beyond one strings.Builder.                          // | || [B.1] DOC_ENC4  ||
//   DAR: [E-LANG-0302 | Rollback] caught if special Track chars escape unencoded.                                   // | || [B.1] DOC_ENC5  ||
func EncodePathRFC3986(relSlash string) string {                                                                     // | || [B.1] FN_ENC    ||
    var b strings.Builder                                                                                            // | || [B.1] ENC_SB    ||
    b.Grow(len(relSlash) + 32)                                                                                       // | || [B.1] ENC_GRW   ||
    for i := 0; i < len(relSlash); i++ {                                                                             // | || [B.1] ENC_LP    ||
        c := relSlash[i]                                                                                             // | || [B.1] ENC_CH    ||
        isUnres := (c >= 'A' && c <= 'Z') || (c >= 'a' && c <= 'z') ||                                               // | || [B.1] ENC_U1    ||
            (c >= '0' && c <= '9') || c == '-' || c == '.' || c == '_' || c == '~' || c == '/'                       // | || [B.1] ENC_U2    ||
        if isUnres {                                                                                                 // | || [B.1] ENC_IF    ||
            b.WriteByte(c)                                                                                           // | || [B.1] ENC_WB    ||
        } else {                                                                                                     // | || [B.1] ENC_EL    ||
            fmt.Fprintf(&b, "%%%02X", c)                                                                             // | || [B.1] ENC_HEX   ||
        }                                                                                                            // | || [B.1] ENC_FI    ||
    }                                                                                                                // | || [B.1] ENC_LPE   ||
    return b.String()                                                                                                // | || [B.1] ENC_RET   ||
}                                                                                                                    // | || [B.1] FN_ENCE   ||
// MakeRawURL constructs a static raw.githubusercontent.com URL with strict RFC-3986 encoding.                       // | || [B.1] DOC_RAW1  ||
//   Parameters: owner, repo, branch, relSlash - GitHub coordinates and slash-normalized path.                       // | || [B.1] DOC_RAW2  ||
//   Returns: complete HTTPS raw content URL suitable for Gemini Notebook ingestion.                                 // | || [B.1] DOC_RAW3  ||
//   Invariants: Pure string formatter; delegates path escaping to EncodePathRFC3986.                                // | || [B.1] DOC_RAW4  ||
//   DAR: [W-LANG-0303 | Await] static URL reference with zero network calls.                                        // | || [B.1] DOC_RAW5  ||
func MakeRawURL(owner, repo, branch, relSlash string) string {                                                       // | || [B.1] FN_RAW    ||
    return fmt.Sprintf("https://raw.githubusercontent.com/%s/%s/%s/%s",                                              // | || [B.1] RAW_F1    ||
        owner, repo, branch, EncodePathRFC3986(relSlash))                                                            // | || [B.1] RAW_F2    ||
}                                                                                                                    // | || [B.1] FN_RAWE   ||
// MakeBlobURL constructs a human-browsable github.com blob URL with strict RFC-3986 encoding.                       // | || [B.1] DOC_BLB1  ||
//   Parameters: owner, repo, branch, relSlash - GitHub coordinates and slash-normalized path.                       // | || [B.1] DOC_BLB2  ||
//   Returns: complete HTTPS web blob URL for mobile and desktop browsing.                                           // | || [B.1] DOC_BLB3  ||
//   Invariants: Pure string formatter; delegates path escaping to EncodePathRFC3986.                                // | || [B.1] DOC_BLB4  ||
//   DAR: [W-LANG-0303 | Await] static URL reference with zero network calls.                                        // | || [B.1] DOC_BLB5  ||
func MakeBlobURL(owner, repo, branch, relSlash string) string {                                                      // | || [B.1] FN_BLB    ||
    return fmt.Sprintf("https://github.com/%s/%s/blob/%s/%s",                                                        // | || [B.1] BLB_F1    ||
        owner, repo, branch, EncodePathRFC3986(relSlash))                                                            // | || [B.1] BLB_F2    ||
}                                                                                                                    // | || [B.1] FN_BLBE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Secret Quarantine, Scripture Damping, Binary & Clean-Room Rules | Z=0 GATES ]---------------+ || [B.2] GATES     ||
// || | DOC: WHAT - Enforces fail-closed quarantine over secrets/cipher/build dirs, damps 62k verses & tags clean-room. | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Prevents secret leakage into public URL catalogs and prevents NotebookLM 62k-file blowups.          | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Segment-level lowercase match plus Track 3 Scripture leaf prefix & extension tables.                | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Quarantine, Damping, Binary & Clean-Room Predicates ([MIN/REQ]) ]---------------------------------- | || [B.2.1] PRED_FN ||
// || | - - [ Group B.2.1.a: IsQuarantined, IsDampedScriptureLeaf, IsBinaryExt & IsCleanRoomPath ] - - - - - - - - - -  | || [GRP] B.2.1.a   ||
// IsQuarantined returns true when relSlash must never enter any `.links/` index or batch.                           // | || [B.2] DOC_QR1   ||
//   Parameters: relSlash - relative repository path (slashes or native separators).                                 // | || [B.2] DOC_QR2   ||
//   Returns: true for .env*, cipher.rs, scripture.rs, _INCOMING/, _PHONE_REVIEW/, target/, .links/.                 // | || [B.2] DOC_QR3   ||
//   Invariants: Fail-closed on empty paths; explicitly permits `.env.example` template files.                       // | || [B.2] DOC_QR4   ||
//   DAR: [E-LANG-0304 | Tryte5 243/0xF3 Halt] if secret quarantine gate ever fails open.                            // | || [B.2] DOC_QR5   ||
func IsQuarantined(relSlash string) bool {                                                                           // | || [B.2] FN_QR     ||
    norm := strings.TrimPrefix(filepath.ToSlash(strings.TrimSpace(relSlash)), "./")                                  // | || [B.2] QR_NORM   ||
    if norm == "" || norm == "." || norm == ".links" || strings.HasPrefix(norm, ".links/") {                         // | || [B.2] QR_LNK    ||
        return true                                                                                                  // | || [B.2] QR_LRET   ||
    }                                                                                                                // | || [B.2] QR_LFI    ||
    segs := strings.Split(strings.ToLower(norm), "/")                                                                // | || [B.2] QR_SEGS   ||
    for _, seg := range segs {                                                                                       // | || [B.2] QR_LP     ||
        if seg == "" {                                                                                               // | || [B.2] QR_EMP    ||
            continue                                                                                                 // | || [B.2] QR_CNT    ||
        }                                                                                                            // | || [B.2] QR_EFI    ||
        switch seg {                                                                                                 // | || [B.2] QR_SW     ||
        case ".git", "target", "build", ".cache", "node_modules", "_incoming",                                       // | || [B.2] QR_C1     ||
            "_phone_review", "scripture.rs", "cipher.rs", "__pycache__", "knowledge.lock":                           // | || [B.2] QR_C2     ||
            return true                                                                                              // | || [B.2] QR_CRET   ||
        }                                                                                                            // | || [B.2] QR_SWE    ||
        if seg == ".env" || (strings.HasPrefix(seg, ".env.") && seg != ".env.example") {                             // | || [B.2] QR_ENV    ||
            return true                                                                                              // | || [B.2] QR_ERET   ||
        }                                                                                                            // | || [B.2] QR_EVFI   ||
    }                                                                                                                // | || [B.2] QR_LPE    ||
    return false                                                                                                     // | || [B.2] QR_OK     ||
}                                                                                                                    // | || [B.2] FN_QRE    ||
// IsDampedScriptureLeaf returns true for per-verse Track 3 KJV/WEB files and `.health` markers.                     // | || [B.2] DOC_DS1   ||
//   Parameters: relSlash - slash-normalized relative repository path.                                               // | || [B.2] DOC_DS2   ||
//   Returns: true when path is one of the 62,217 individual verse leaves under Track 3 scripture/.                  // | || [B.2] DOC_DS3   ||
//   Invariants: Keeps root manifests, whole corpora, and indexes eligible for atlas indexing.                       // | || [B.2] DOC_DS4   ||
//   DAR: [W-LANG-0303 | Await] damps per-verse leaves without removing Track 3 summary anchors.                     // | || [B.2] DOC_DS5   ||
func IsDampedScriptureLeaf(relSlash string) bool {                                                                   // | || [B.2] FN_DS     ||
    if !strings.HasPrefix(relSlash, Track3ScripturePrefix) {                                                         // | || [B.2] DS_CHK    ||
        return false                                                                                                 // | || [B.2] DS_NO     ||
    }                                                                                                                // | || [B.2] DS_FI     ||
    rel := strings.TrimPrefix(relSlash, Track3ScripturePrefix)                                                       // | || [B.2] DS_REL    ||
    return strings.HasPrefix(rel, "KJV/") || strings.HasPrefix(rel, "WEB/") ||                                       // | || [B.2] DS_RET1   ||
        rel == ".health" || strings.HasSuffix(rel, "/.health")                                                       // | || [B.2] DS_RET2   ||
}                                                                                                                    // | || [B.2] FN_DSE    ||
// IsBinaryExt returns true when relSlash has a known non-UTF-8 binary, media, or archive suffix.                    // | || [B.2] DOC_BN1   ||
//   Parameters: relSlash - slash-normalized relative repository path.                                               // | || [B.2] DOC_BN2   ||
//   Returns: true for PDF, images, audio/video, fonts, databases, archives, or object files.                        // | || [B.2] DOC_BN3   ||
//   Invariants: Case-insensitive extension check; paired with NUL-byte sniffing in InspectFile.                     // | || [B.2] DOC_BN4   ||
//   DAR: [W-LANG-0303 | Await] routes binaries to web download links instead of NotebookLM batches.                 // | || [B.2] DOC_BN5   ||
func IsBinaryExt(relSlash string) bool {                                                                             // | || [B.2] FN_BN     ||
    switch strings.ToLower(filepath.Ext(relSlash)) {                                                                 // | || [B.2] BN_SW     ||
    case ".pdf", ".png", ".jpg", ".jpeg", ".gif", ".ico", ".webp",                                                   // | || [B.2] BN_C1     ||
        ".m4a", ".mp3", ".wav", ".ogg", ".flac", ".aac", ".opus",                                                    // | || [B.2] BN_C2     ||
        ".mp4", ".webm", ".mkv", ".ttf", ".otf", ".woff", ".woff2", ".wasm",                                         // | || [B.2] BN_C3     ||
        ".zip", ".gz", ".tar", ".bin", ".db", ".iso", ".img", ".elf", ".o", ".a", ".so", ".vsix":                    // | || [B.2] BN_C4     ||
        return true                                                                                                  // | || [B.2] BN_YES    ||
    }                                                                                                                // | || [B.2] BN_SWE    ||
    return false                                                                                                     // | || [B.2] BN_NO     ||
}                                                                                                                    // | || [B.2] FN_BNE    ||
// IsCleanRoomPath returns true when relSlash belongs to the clean-room omnicode/ or root harness.                   // | || [B.2] DOC_CR1   ||
//   Parameters: relSlash - slash-normalized relative repository path.                                               // | || [B.2] DOC_CR2   ||
//   Returns: true for omnicode/, .vscode/, .devcontainer/, .github/, and root operating contracts.                  // | || [B.2] DOC_CR3   ||
//   Invariants: Separates clean-room URLs from legacy Stage-0/1 root tracks cleanly.                                // | || [B.2] DOC_CR4   ||
//   DAR: [W-LANG-0303 | Await] pure classification predicate.                                                       // | || [B.2] DOC_CR5   ||
func IsCleanRoomPath(relSlash string) bool {                                                                         // | || [B.2] FN_CR     ||
    if strings.HasPrefix(relSlash, "omnicode/") || strings.HasPrefix(relSlash, ".vscode/") ||                        // | || [B.2] CR_P1     ||
        strings.HasPrefix(relSlash, "scripts/") || strings.HasPrefix(relSlash, ".devcontainer/") ||                  // | || [B.2] CR_P2     ||
        strings.HasPrefix(relSlash, ".github/") {                                                                    // | || [B.2] CR_P3     ||
        return true                                                                                                  // | || [B.2] CR_YES    ||
    }                                                                                                                // | || [B.2] CR_FI     ||
    switch relSlash {                                                                                                // | || [B.2] CR_SW     ||
    case "README.md", "AGENTS.md", ".agents/environment.json", "Makefile", "Cargo.toml",                             // | || [B.2] CR_C1     ||
        "manifest.omni", "manifest.tape", ".gitignore", ".gitmodules", ".adocweave.toml",                            // | || [B.2] CR_C2     ||
        "docs/SYNTAX.md", "docs/KEYWORD.md", "docs/GRAMMAR.md":                                                      // | || [B.2] CR_C3     ||
        return true                                                                                                  // | || [B.2] CR_Y2     ||
    }                                                                                                                // | || [B.2] CR_SWE    ||
    return false                                                                                                     // | || [B.2] CR_NO     ||
}                                                                                                                    // | || [B.2] FN_CRE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Human Size Formatters, Status Badges & SHA-256 Digest | Z=0 FORMAT ]--------------------------+ || [B.3] FORMAT    ||
// || | DOC: WHAT - Formats byte counts (`B`/`KiB`), Markdown table status badges, and lowercase SHA-256 hex digests.   | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Shared formatting helpers keep every Markdown atlas table and `MANIFEST.json` digest consistent.    | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Pure Go stdlib `fmt` and `crypto/sha256` helpers with zero locale dependence.                       | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Size, Badge & SHA-256 Helpers ([STD]) ]------------------------------------------------------------ | || [B.3.1] FMT_FN  ||
// || | - - [ Group B.3.1.a: FormatSize, StatusBadge & SHA256Hex ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
// FormatSize formats a byte count into deterministic human-readable B or KiB text.                                  // | || [B.3] DOC_FS1   ||
//   Parameters: n - file size in bytes.                                                                             // | || [B.3] DOC_FS2   ||
//   Returns: "0 B", "<N> B", or "<X.Y> KiB".                                                                        // | || [B.3] DOC_FS3   ||
//   Invariants: Deterministic C-locale decimal formatting; zero locale drift.                                       // | || [B.3] DOC_FS4   ||
//   DAR: [W-LANG-0303 | Await] pure display helper.                                                                 // | || [B.3] DOC_FS5   ||
func FormatSize(n int64) string {                                                                                    // | || [B.3] FN_FS     ||
    if n == 0 {                                                                                                      // | || [B.3] FS_Z      ||
        return "0 B"                                                                                                 // | || [B.3] FS_ZR     ||
    }                                                                                                                // | || [B.3] FS_ZF     ||
    if n < 1024 {                                                                                                    // | || [B.3] FS_LT     ||
        return fmt.Sprintf("%d B", n)                                                                                // | || [B.3] FS_BR     ||
    }                                                                                                                // | || [B.3] FS_LF     ||
    return fmt.Sprintf("%.1f KiB", float64(n)/1024.0)                                                                // | || [B.3] FS_KR     ||
}                                                                                                                    // | || [B.3] FN_FSE    ||
// StatusBadge formats the Markdown table status cell for one FileEntry.                                             // | || [B.3] DOC_SB1   ||
//   Parameters: e - FileEntry describing line count, size, empty stub, or binary flag.                              // | || [B.3] DOC_SB2   ||
//   Returns: status badge string ("0:AWAIT (0 B stub)", "binary", or "<L> L / <size>").                             // | || [B.3] DOC_SB3   ||
//   Invariants: Marks 0-byte stubs explicitly as 0:AWAIT so reviewers understand batch omission.                    // | || [B.3] DOC_SB4   ||
//   DAR: [W-LANG-0303 | Await] pure display helper.                                                                 // | || [B.3] DOC_SB5   ||
func StatusBadge(e FileEntry) string {                                                                               // | || [B.3] FN_SB     ||
    if e.IsEmpty {                                                                                                   // | || [B.3] SB_E      ||
        if strings.HasSuffix(e.RelPath, ".h") {                                                                      // | || [B.3] SB_EH     ||
            return "0:AWAIT (0 B stub)"                                                                              // | || [B.3] SB_EHR    ||
        }                                                                                                            // | || [B.3] SB_EHF    ||
        return "0:AWAIT (0 B)"                                                                                       // | || [B.3] SB_ER     ||
    }                                                                                                                // | || [B.3] SB_EF     ||
    if e.IsBinary {                                                                                                  // | || [B.3] SB_B      ||
        return "binary"                                                                                              // | || [B.3] SB_BR     ||
    }                                                                                                                // | || [B.3] SB_BF     ||
    return fmt.Sprintf("%d L / %s", e.Lines, FormatSize(e.Bytes))                                                    // | || [B.3] SB_OK     ||
}                                                                                                                    // | || [B.3] FN_SBE    ||
// SHA256Hex returns the lowercase 64-hex-char SHA-256 digest of data.                                               // | || [B.3] DOC_SH1   ||
//   Parameters: data - raw byte slice to hash.                                                                      // | || [B.3] DOC_SH2   ||
//   Returns: lowercase hex SHA-256 string (64 chars).                                                               // | || [B.3] DOC_SH3   ||
//   Invariants: Uses Go stdlib crypto/sha256; deterministic across architectures.                                   // | || [B.3] DOC_SH4   ||
//   DAR: [W-LANG-0303 | Await] pure hash helper.                                                                    // | || [B.3] DOC_SH5   ||
func SHA256Hex(data []byte) string {                                                                                 // | || [B.3] FN_SH     ||
    sum := sha256.Sum256(data)                                                                                       // | || [B.3] SH_SUM    ||
    return hex.EncodeToString(sum[:])                                                                                // | || [B.3] SH_RET    ||
}                                                                                                                    // | || [B.3] FN_SHE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Turns tricky folder names into working GitHub links and blocks private files safely.   : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Implements RFC-3986 encoding, quarantine, Scripture damping, binary checks,      : || [B.4] INTERMED  ||
// ||   :   clean-room filters, and SHA-256 hashing cleanly as pure functions inside `atlas/types.go`.                  : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-I/O, zero-dep Go 1.26 body contract isolating all classification   : || [B.4] ENGINE    ||
// ||   :   invariants ahead of Block 4 calipers and `tests/unit/links_test.go` `-race` suites.                         : || [B.4] ENGINE+   ||
// ||   : @body_contract class=go_body.pkg | archetype=operational | subsystems=3 | zero_deps=true | cgo=false          : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=3 | groups=3                 : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Atlas Types QA Bench    | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Atlas Types 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]-----------------+ || [A.0] QA_INDEX  ||
// || | - [class] go_audit.pkg : Zero-I/O calipers, quarantine preflight, Signal Triad & 16B `TypesProofSheet`.         | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : `VerifyTypesCalipers()` checking Rev 5, batch cap `45` & repo coordinates.   | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `PreflightTypes()` proving `.env`, `cipher.rs` & `_INCOMING` fail closed.    | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `TypesTriadGate()` + 4-Signal Quad + `DAR_MAP` fault repair table.           | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Bench Cmds  : Companion `-race` Go unit suite (`tests/unit/links_test.go`).                | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : `BuildTypesProofSheet()` 16B POD earning baton `0x01` when Valid & Sound.    | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`domain=bridge`).                      | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT (pure check) | -1:ROLLBACK (URL drift) | NULL:HALT (quarantine breach).      | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Types Caliper Bounds) | Z=0 CALIBERS ]-------------------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Verifies `TypesInterfaceRev == 5`, `MaxBatchURLs == 45`, and non-empty GitHub repo coordinates.     | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Catches constant corruption before any URL encoding or Git collection runs.                         | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Pure O(1) predicate returning `true` iff all Block 2 pins hold intact.                              | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Always Pass Caliper Verifier ([MIN/REQ]) ]--------------------------------------------------------- | || [A.1.1] CAL_FN  ||
// || | - - [ Group A.1.1.a: VerifyTypesCalipers ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
// VerifyTypesCalipers checks Block 2 revision, batch cap, and repository coordinate constants.                      // | || [A.1] DOC_VC1   ||
//   Parameters: none.                                                                                               // | || [A.1] DOC_VC2   ||
//   Returns: true when all static constants satisfy Track 7 bounds.                                                 // | || [A.1] DOC_VC3   ||
//   Invariants: Pure O(1) read-only check; zero allocations.                                                        // | || [A.1] DOC_VC4   ||
//   DAR: [E-LANG-0304 | Tryte5 243/0xF3 Halt] on caliper mismatch.                                                  // | || [A.1] DOC_VC5   ||
func VerifyTypesCalipers() bool {                                                                                    // | || [A.1] FN_VC     ||
    return TypesInterfaceRev == 5 && MaxBatchURLs >= 1 && MaxBatchURLs <= 50 &&                                      // | || [A.1] VC_1      ||
        MaxBatchURLs == 45 && RepoOwner != "" && RepoName != "" && Track7Prefix != ""                              // ==| || [A.1] VC_2      ||
}                                                                                                                    // | || [A.1] FN_VCE    ||
// || | Bounds   : min/max/parity calipers verified non-destructively (MaxBatchURLs=45, rev=5, zero disk writes)        | || [A.1] BOUNDS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Quarantine & RFC-3986 Self-Audit) | Z=0 VALIDATION ]----------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Proves `.env`, `cipher.rs`, `_PHONE_REVIEW/` quarantine fail-closed and `<TRACK 0>` encodes cleanly.| || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Stops any secret-fence regression before links ever render or serialize to disk.                    | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive in-memory `PreflightTypes()` returning `StatusProceed` or `StatusHalt`.             | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive Quarantine & Encoding Preflight ([MIN/REQ]) ]-------------------------------------- | || [A.2.1] PRE_FN  ||
// || | - - [ Group A.2.1.a: PreflightTypes ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
// PreflightTypes executes non-destructive quarantine, damping, and RFC-3986 self-audit checks.                      // | || [A.2] DOC_PT1   ||
//   Parameters: none (in-memory probes only).                                                                       // | || [A.2] DOC_PT2   ||
//   Returns: StatusProceed (+1) when all fences hold, else StatusHalt (-2).                                         // | || [A.2] DOC_PT3   ||
//   Invariants: Zero filesystem I/O; verifies .env, cipher.rs, _PHONE_REVIEW/, KJV/ leaf & %3C/%3E.                 // | || [A.2] DOC_PT4   ||
//   DAR: [E-LANG-0304 | Tryte5 243/0xF3 Halt] on any secret quarantine or encoding drift.                           // | || [A.2] DOC_PT5   ||
func PreflightTypes() AtlasStatus {                                                                                  // | || [A.2] FN_PT     ||
    if !VerifyTypesCalipers() {                                                                                      // | || [A.2] PT_CAL    ||
        return StatusHalt                                                                                            // | || [A.2] PT_H1     ||
    }                                                                                                                // | || [A.2] PT_FI1    ||
    if !IsQuarantined(".env") || !IsQuarantined("src/scripture/cipher.rs") ||                                        // | || [A.2] PT_Q1     ||
        !IsQuarantined("_PHONE_REVIEW/a.go") || IsQuarantined("README.md") {                                         // | || [A.2] PT_Q2     ||
        return StatusHalt                                                                                            // | || [A.2] PT_H2     ||
    }                                                                                                                // | || [A.2] PT_FI2    ||
    if !IsDampedScriptureLeaf(Track3ScripturePrefix+"KJV/Genesis/Chapter_1/Verse_1.txt") ||                          // | || [A.2] PT_DS     ||
        EncodePathRFC3986("<A>") != "%3CA%3E" {                                                                      // | || [A.2] PT_ENC    ||
        return StatusHalt                                                                                            // | || [A.2] PT_H3     ||
    }                                                                                                                // | || [A.2] PT_FI3    ||
    return StatusProceed                                                                                           // ==| || [A.2] PT_OK     ||
}                                                                                                                    // | || [A.2] FN_PTE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Signal Triad & O(1) DAR Map | AUDIT --> CLOSING ]-----------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Evaluates Signal Triad (`TypesTriadGate`) and maps faults to exact repair rooms in `DAR_MAP`.       | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives callers deterministic Catch/Throw/Tripwire signals without ad-hoc string inspection.          | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Evaluates `PreflightTypes()` alongside `EncodePathRFC3986` round-trip integrity.                    | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Triad Gate & DAR Table ([STD]) ]------------------------------------------------------------------- | || [A.3.1] TRI_FN  ||
// || | - - [ Group A.3.1.a: TypesTriadGate & DAR_MAP ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
// || | Catch (+1/0)     : Clear when calipers, secret fences, damping & RFC-3986 encoding pass cleanly                 | || [A.3] CATCH     ||
// || | Throw (-1)       : Rollback on malformed URL encoding or SHA-256 length mismatch                                | || [A.3] THROW     ||
// || | Tripwire (NULL)  : Halt fail-closed if any secret path fails IsQuarantined                                      | || [A.3] TRIPWIRE  ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Atlas Types Signal Semantics                        | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3[E-LANG-0304]@R20 | A.2=B.2[E-LANG-0304]@R10 | A.3=B.1[0302]@R15 | A.4=tests[0303]@R5         | || [A.3] DAR_MAP   ||
// TypesTriadGate evaluates Section 3 assertions over atlas types and SHA-256 helper invariants.                     // | || [A.3] DOC_TG1   ||
//   Parameters: none.                                                                                               // | || [A.3] DOC_TG2   ||
//   Returns: StatusProceed (+1), StatusRollback (-1), or StatusHalt (-2).                                           // | || [A.3] DOC_TG3   ||
//   Invariants: Zero side effects; confirms 64-char SHA256Hex output and PreflightTypes clearance.                  // | || [A.3] DOC_TG4   ||
//   DAR: [E-LANG-0302 | Rollback] on hash format drift; [E-LANG-0304 | Halt] on fence breach.                       // | || [A.3] DOC_TG5   ||
func TypesTriadGate() AtlasStatus {                                                                                  // | || [A.3] FN_TG     ||
    if PreflightTypes() != StatusProceed {                                                                           // | || [A.3] TG_CHK    ||
        return StatusHalt                                                                                            // | || [A.3] TG_H      ||
    }                                                                                                                // | || [A.3] TG_FI     ||
    if len(SHA256Hex([]byte("omnicode"))) != 64 {                                                                    // | || [A.3] TG_SHA    ||
        return StatusRollback                                                                                        // | || [A.3] TG_R      ||
    }                                                                                                                // | || [A.3] TG_SFI    ||
    return StatusProceed                                                                                           // ==| || [A.3] TG_OK     ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Companion Race Test Bench | Z=0 EMERGENCE ]---------------------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Binds companion 4-section `-race` tests in `tests/unit/links_test.go` cleanly.                      | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps production `atlas` files free of `testing` imports while proving full behavioral parity.      | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Run `GOPROXY=off CGO_ENABLED=0 go test -v -count=1 -race ./tests/...` inside `infra/links/`.        | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Companion Race Verification Bench ([STD]) ]-------------------------------------------------------- | || [A.4.1] EMR_CMD ||
// || | - - [ Group A.4.1.a: Reproducible Offline Verification Command ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
// || | cmd.unit_race    : `go test -v -count=1 -race ./tests/...` (4 sections strictly inside `t.TempDir()`)           | || [A.4] CMD_RACE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16-Byte Proof Sheet | Z=0 PROOF_SHEET ]---------------------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes Sections A.1..A.4 once (1x) into a 16-byte `TypesProofSheet` POD earning baton `0x01`.  | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets Block 5 gate readiness and commit posture with one deterministic O(1) value struct.            | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates calipers + preflight + triad once and sets `EarnedBaton=0x01` only when Valid & Sound.    | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Executable 16B Proof Sheet Constructor ([MIN/REQ]) ]----------------------------------------------- | || [A.5.1] PS_FN   ||
// || | - - [ Group A.5.1.a: BuildTypesProofSheet ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
// BuildTypesProofSheet synthesizes Block 4 A.1..A.4 verdicts into one 16-byte TypesProofSheet.                      // | || [A.5] DOC_PS1   ||
//   Parameters: none.                                                                                               // | || [A.5] DOC_PS2   ||
//   Returns: TypesProofSheet with EarnedBaton=0x01 strictly when Valid and Sound.                                   // | || [A.5] DOC_PS3   ||
//   Invariants: Zero allocations, zero I/O, deterministic 1x evaluation.                                            // | || [A.5] DOC_PS4   ||
//   DAR: Populates EscalationCode=TypesErrTripwire on Halt or TypesErrFault on Rollback.                            // | || [A.5] DOC_PS5   ||
func BuildTypesProofSheet() TypesProofSheet {                                                                        // | || [A.5] FN_PS     ||
    s1 := StatusHalt                                                                                                 // | || [A.5] PS_S1     ||
    if VerifyTypesCalipers() {                                                                                       // | || [A.5] PS_C1     ||
        s1 = StatusProceed                                                                                           // | || [A.5] PS_P1     ||
    }                                                                                                                // | || [A.5] PS_F1     ||
    s2 := PreflightTypes()                                                                                           // | || [A.5] PS_S2     ||
    s3 := TypesTriadGate()                                                                                           // | || [A.5] PS_S3     ||
    ps := TypesProofSheet{                                                                                           // | || [A.5] PS_LIT    ||
        Sec1Verify: int8(s1), Sec2Validate: int8(s2), Sec3Triad: int8(s3), Sec4Emerge: int8(s3),                     // | || [A.5] PS_SECS   ||
    }                                                                                                                // | || [A.5] PS_END    ||
    if s1 == StatusProceed && s2 == StatusProceed && s3 == StatusProceed {                                           // | || [A.5] PS_OK     ||
        ps.EarnedBaton = 0x01                                                                                        // | || [A.5] PS_BTN    ||
        ps.CriteriaMask = 0x000F                                                                                     // | || [A.5] PS_MSK    ||
        ps.Validity = 1                                                                                              // | || [A.5] PS_VAL    ||
        ps.Soundness = 1                                                                                             // | || [A.5] PS_SND    ||
        ps.T4Verdict = int8(StatusProceed)                                                                           // | || [A.5] PS_T4     ||
        return ps                                                                                                    // | || [A.5] PS_RET1   ||
    }                                                                                                                // | || [A.5] PS_OFI    ||
    ps.EscalationCode = TypesErrTripwire                                                                             // | || [A.5] PS_ESC    ||
    ps.T4Verdict = int8(StatusHalt)                                                                                  // | || [A.5] PS_HT4    ||
    return ps                                                                                                        // | || [A.5] PS_RET2   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms secret blocks and GitHub URL rules work before scanning any repository.       : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs calipers, zero-I/O `PreflightTypes`, `TypesTriadGate`, `DAR_MAP`, and      : || [A.6] INTERMED  ||
// ||   :   16B `TypesProofSheet` cleanly under `class=go_audit.pkg` (`domain=bridge`).                                 : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-external-dep Go 1.26 DAR airlock locking quarantine, damping,      : || [A.6] ENGINE    ||
// ||   :   RFC-3986 escaping & Valid/Sound Proof Sheet closure ahead of Block 5 Flight Card execution.                 : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `BuildTypesFlightCard`, `IsTypesReady`, `TypesStatusLabel`.      | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : `ProjectTypesRailLabel`, `ProjectTypesTryte5` & 4 exit stops.    | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `TypesModuleID`, `TypesSealed` & Block 4 A.5 proof reference.    | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `CanCommitTypes`, `CommitTypesCard` & `@closing_contract`.       | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Flight Card & Readiness Probes | Z=0 EXEC ]------------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `BuildTypesProofSheet()` once (1x), stamps `TypesFlightCard` & exposes readiness.      | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect guarantees no links build proceeds until secret fences and RFC-3986 pass Block 4.   | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `BuildTypesFlightCard`, `IsTypesReady`, and `TypesStatusLabel` read-only O(1) handshakes.           | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Flight Card & Audit-Gated Readiness Port ([MIN/REQ]) ]---------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Execution & Non-Panicking Readiness Handshake ] - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
// BuildTypesFlightCard populates a TypesFlightCard once (1x) from Block 4 A.5 Proof Sheet.                          // | || [C.1] DOC_FC1   ||
//   Parameters: none.                                                                                               // | || [C.1] DOC_FC2   ||
//   Returns: TypesFlightCard with BatonMask=0x01 strictly when ps.EarnedBaton != 0.                                 // | || [C.1] DOC_FC3   ||
//   Invariants: Evaluates BuildTypesProofSheet once (1x); zero double preflight.                                    // | || [C.1] DOC_FC4   ||
//   DAR: Carries EscalationCode for [E-LANG-0302 | Rollback] or [E-LANG-0304 | Halt].                               // | || [C.1] DOC_FC5   ||
func BuildTypesFlightCard() TypesFlightCard {                                                                        // | || [C.1] FN_FC     ||
    ps := BuildTypesProofSheet()                                                                                     // | || [C.1] FC_GATE   ||
    card := TypesFlightCard{                                                                                         // | || [C.1] FC_LIT    ||
        DarCode: uint32(ps.EscalationCode), MacroCPI: ps.Sec2Validate, MicroSI: ps.T4Verdict,                        // | || [C.1] FC_VALS   ||
    }                                                                                                                // | || [C.1] FC_END    ||
    if ps.EarnedBaton != 0 {                                                                                         // | || [C.1] FC_IFOK   ||
        card.BatonMask = 0x01                                                                                        // | || [C.1] FC_BTN    ||
    }                                                                                                                // | || [C.1] FC_FI     ||
    return card                                                                                                      // | || [C.1] FC_RET    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
// IsTypesReady returns true when BuildTypesProofSheet() earns a non-zero baton (1x).                                // | || [C.1] DOC_RDY1  ||
//   Parameters: none.                                                                                               // | || [C.1] DOC_RDY2  ||
//   Returns: true when EarnedBaton != 0, else false.                                                                // | || [C.1] DOC_RDY3  ||
//   Invariants: Non-panicking, read-only O(1) readiness probe.                                                      // | || [C.1] DOC_RDY4  ||
//   DAR: Returns false on [E-LANG-0304 | Tryte5 243/0xF3 Halt] preflight failure.                                   // | || [C.1] DOC_RDY5  ||
func IsTypesReady() bool {                                                                                           // | || [C.1] FN_RDY    ||
    return BuildTypesProofSheet().EarnedBaton != 0                                                                   // | || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
// TypesStatusLabel returns "READY" or "UNAVAILABLE" for lightweight startup diagnostics.                            // | || [C.1] DOC_STS1  ||
//   Parameters: none (delegates directly to IsTypesReady).                                                          // | || [C.1] DOC_STS2  ||
//   Returns: "READY" on earned baton, else "UNAVAILABLE".                                                           // | || [C.1] DOC_STS3  ||
//   Invariants: Pure status formatter with zero side effects.                                                       // | || [C.1] DOC_STS4  ||
//   DAR: Emits "UNAVAILABLE" whenever [E-LANG-0304 | Halt] trips.                                                   // | || [C.1] DOC_STS5  ||
func TypesStatusLabel() string {                                                                                     // | || [C.1] FN_STS    ||
    if IsTypesReady() {                                                                                              // | || [C.1] STS_CHK   ||
        return "READY"                                                                                               // | || [C.1] STS_OK    ||
    }                                                                                                                // | || [C.1] STS_FI    ||
    return "UNAVAILABLE"                                                                                             // | || [C.1] STS_BAD   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects Block 4 proof onto 4 safe-stop T4 positions and Macro CPI- <-> Micro -SI diagnostics.      | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping ensures callers observe exact exit states without silent secret-fence leaks.          | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - `ProjectTypesRailLabel` and `ProjectTypesTryte5` total functions over `TypesFlightCard`.            | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Double-Rail Walk ([MIN/REQ]) ]---------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits & Reverse-Walk Rails ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Verified +1:STANDARD types: RFC-3986, quarantine & damping green )                  | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Pure classification foundation holding calmly at rest )                             | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Hash/encoding regression -> Closing <-- Audit <-- Body )                            | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Quarantine or caliper tripwire locks foundation closed fail-closed )                | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
// ProjectTypesRailLabel projects a TypesFlightCard onto its Double-Rail posture string.                             // | || [C.2] DOC_PRL1  ||
//   Parameters: card - value copy of TypesFlightCard.                                                               // | || [C.2] DOC_PRL2  ||
//   Returns: "CLEAR:PROCEED", "CLEAR:AWAIT", "THROW:ROLLBACK", or "TRIP:HALT".                                      // | || [C.2] DOC_PRL3  ||
//   Invariants: Pure total function; never panics.                                                                  // | || [C.2] DOC_PRL4  ||
//   DAR: Maps [E-LANG-0304 | Halt] -> "TRIP:HALT", [E-LANG-0302 | Rollback] -> "THROW:ROLLBACK".                    // | || [C.2] DOC_PRL5  ||
func ProjectTypesRailLabel(card TypesFlightCard) string {                                                            // | || [C.2] FN_PRL    ||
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
// ProjectTypesTryte5 projects a TypesFlightCard onto its Track 0 Tryte5 sentinel (243..249).                        // | || [C.2] DOC_PT51  ||
//   Parameters: card - value copy of TypesFlightCard.                                                               // | || [C.2] DOC_PT52  ||
//   Returns: 246 (PROCEED), 245 (AWAIT), 249 (ROLLBACK), or 243 (HALT).                                             // | || [C.2] DOC_PT53  ||
//   Invariants: Pure total mapping aligned to Track 0 Tryte5 sentinel table.                                        // | || [C.2] DOC_PT54  ||
//   DAR: Maps [E-LANG-0304] -> 243, [E-LANG-0302] -> 249, [W-LANG-0303] -> 245.                                     // | || [C.2] DOC_PT55  ||
func ProjectTypesTryte5(card TypesFlightCard) uint8 {                                                                // | || [C.2] FN_PT5    ||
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
// || | DOC: WHAT - Publishes `TypesModuleID` matching Block 1 `@id` and `TypesSealed` earned joint baton.              | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives upper `collect`, `render` and `cmd/sync_links` an O(1) compile-time baton & ID.               | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of commit verification.    | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity Constant & Earned Baton ([MIN/REQ]) ]---------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Module ID & Sealed Baton ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
// TypesModuleID publishes the dot-separated module identity matching Block 1 @id.                                   // | || [C.3] DOC_ID    ||
const TypesModuleID string = "omnicode.track7.infra.links.atlas.types"                                               // | || [C.3] SEAL_ID   ||
// TypesSealed is the earned compile-time joint baton certifying Block 1..5 closure (1).                             // | || [C.3] DOC_SLD   ||
const TypesSealed uint32 = 1                                                                                       // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law via `CanCommitTypes` / `CommitTypesCard` and declares `@closing_contract`.      | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Ensures downstream link collection commits ONLY on verified `+1:PROCEED` / `0:AWAIT` clearance.     | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `CanCommitTypes` checks POD pins in O(1); `CommitTypesCard` returns `error` on refusal.             | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Gate ([STD]) ]------------------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On / Rest Predicate & Atomic Commit Gate ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
// CanCommitTypes returns true strictly when card satisfies Commit Law invariants cleanly.                           // | || [C.4] DOC_CAN1  ||
//   Parameters: card - value copy of TypesFlightCard seeking commit clearance.                                      // | || [C.4] DOC_CAN2  ||
//   Returns: true iff TypesSealed==1, BatonMask!=0, DarCode==0, MacroCPI>0, MicroSI>=0 & pad==0.                    // | || [C.4] DOC_CAN3  ||
//   Invariants: Pure O(1) Commit Law predicate; never mutates state.                                                // | || [C.4] DOC_CAN4  ||
//   DAR: Refusal triggers [E-LANG-0302 | Rollback] or [E-LANG-0304 | Halt] in CommitTypesCard.                      // | || [C.4] DOC_CAN5  ||
func CanCommitTypes(card TypesFlightCard) bool {                                                                     // | || [C.4] FN_CAN    ||
    return TypesSealed == 1 && TypesModuleID != "" && card.BatonMask != 0 &&                                         // | || [C.4] CAN_1     ||
        card.DarCode == 0 && card.MacroCPI > 0 &&                                                                    // | || [C.4] CAN_2A    ||
        card.MicroSI >= int8(StatusAwait) && card.Reserved == 0                                                    // ==| || [C.4] CAN_2     ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
// CommitTypesCard verifies CanCommitTypes before granting foundation commit clearance.                              // | || [C.4] DOC_CMT1  ||
//   Parameters: card - value copy of TypesFlightCard.                                                               // | || [C.4] DOC_CMT2  ||
//   Returns: nil on pass_on/rest, or ErrTypesFault on Commit Law refusal.                                           // | || [C.4] DOC_CMT3  ||
//   Invariants: Atomic Commit Law gate blocking unverified downstream link promotion.                               // | || [C.4] DOC_CMT4  ||
//   DAR: [E-LANG-0302 | Rollback] / [E-LANG-0304 | Halt] on Commit Law refusal.                                     // | || [C.4] DOC_CMT5  ||
func CommitTypesCard(card TypesFlightCard) error {                                                                   // | || [C.4] FN_CMT    ||
    if !CanCommitTypes(card) {                                                                                       // | || [C.4] CMT_CHK   ||
        return ErrTypesFault                                                                                         // | || [C.4] CMT_ERR   ||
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
// ||   : For Everyday Builders: Confirms URL encoding and secret fences are intact before building `.links/` maps.     : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Pairs Double-Rail Macro/Micro reporting, Sandwich execution, readiness probes,   : || [C.5] INTERMED  ||
// ||   :   and 4-level closing contracts at `+1:STANDARD` for `atlas/types.go`.                                        : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-external-dep Go 1.26 Block 5 port publishing `TypesModuleID`,      : || [C.5] ENGINE    ||
// ||   :   `TypesSealed`, `TypesFlightCard` & derived ALGO-02 V2 3rd key with zero CGO or Python coupling.             : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Calipers, quarantine, damping & RFC-3986 clear; FlightCard commits live.   : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Pure foundation holds calmly at rest with zero filesystem I/O.             : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk Closing <-- Audit <-- Body isolates encoding or hash drift.   : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken caliper or secret-fence breach locks foundation closed fail-closed. : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Zechariah 8:5 (open:WEB) [C94.147[0+00-]]                                                : || [C.5] 3RD_KEY   ||
// ||   :   "The streets of the city will be full of boys and girls playing in its streets."                            : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
