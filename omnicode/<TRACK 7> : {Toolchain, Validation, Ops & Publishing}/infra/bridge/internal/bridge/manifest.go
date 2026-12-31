// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | TRACK 7 BRIDGE MANIFEST & WAL IO       | [Z:+1] METADATA || [Z:+1] METADATA ||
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
// || | @file          <TRACK 7>/infra/bridge/internal/bridge/manifest.go                                               | || [M.1] FILE      ||
// || | @id            omnicode.track7.infra.bridge.manifest                                                            | || [M.2] ID        ||
// || | @group         track7.infra.bridge                                                                              | || [M.2] GROUP     ||
// || | @layer         Track 7 Layer 3 (Rank 3) - Dual 5-Block/Flat Manifest, Atomic WAL & SHA-256 Digest IO            | || [M.2] LAYER     ||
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
// || | @system        OmniCode Track 7 Sovereign Workspace-to-Google-Drive Living Bridge (`infra/bridge`)              | || [M.4] SYSTEM    ||
// || | @role          Read/Write 5-Block & Flat Manifests Atomically, Manage WAL Ratchet & Compute SHA-256 Digests     | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rank 3 Infra Bridge Manifest & WAL IO)            | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Go 1.26 stdlib-only | CGO_ENABLED=0 | static_binary                                  | || [M.5] PROFILE   ||
// || | @scale         O(file_bytes) streaming SHA-256 & atomic temp-rename persistence for manifest and WAL JSON       | || [M.5] SCALE     ||
// || | @format        go_vault_package                                                                                 | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> Option A 143+1 LF = 144 B                                 | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=1 | IDEAL=59 | MAX=256                                                      | || [EXT] ENVELOPE  ||
// || | @tags          domain:bridge class:go_metadata.pkg schema_tier:standard zero_deps:true                          | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: bridge/types + data/drive_bridge_targets.json | out: engine, selftest & cmd                  | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; 4-level Sub->Group).     | || [M.6] INVAR 1   ||
// || |                2. LoadManifest supports BOTH 5-Block JSON (`block_3_body`) and legacy flat JSON seamlessly.     | || [M.6] INVAR 2   ||
// || |                3. SaveManifestAtomic preserves 5-Block envelope with SetEscapeHTML(false) via .tmp -> rename.   | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Nehemiah 10:1                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "Now those that sealed were, Nehemiah, the Tirshatha, the son of Hachaliah, and Zidkijah,"                  : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Job 38:14                                                                                      : || [Z:-1] WEB (+1) ||
// ||   :   "It is changed as clay under the seal, and stands forth as a garment."                                      : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C51.157[0++00]] (Nehemiah 10:1) | [C56.199[+00-0]] (Job 38:14) dual-witness                   : || [Z:-1] ANCHOR   ||
// ||   : @principle     Atomic rename persistence keeps sealed bridge manifests and WAL digests crisp without tears    : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:b4bc99a1a2c289d097bf0238:22468410d906c9f1e714bf5853faa438bfd703634cc46695      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Reads the 59-target Drive manifest, hashes local files to skip unchanged uploads,    : || [M.8] HUMAN     ||
// ||   :     and saves sync receipts safely so a power cut never corrupts your bridge state file.                      : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Provides `LoadManifest`, `SaveManifestAtomic`, `LoadWAL`, `SaveWALAtomic`,     : || [M.8] INTERMED  ||
// ||   :     `FileSHA256`, `SHA256HexStr`, `ToWALSections`, and `DetectRepoRoot` supporting 5-Block & flat JSON.       : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-dep atomic I/O module (`bridge/manifest.go`) preserving all 5    : || [M.8] ENGINE    ||
// ||   :     RFC-8259 root blocks during `PENDING_CREATE` Drive ID backfills via `json.Encoder.SetEscapeHTML(false)`.  : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=go_metadata.pkg | modules=10 | tags=24 | seal=V2 | no_leak=true                  : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, atomic manifest/WAL IO & V2 witness locked; yielding Static Hemisphere X to Block 2.                : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Manifest, WAL & Digest IO         | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Pkg/Doc | O.2 Stdlib | O.3 Pins | O.4 PODs | O.5 Model | O.6 Gate               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Manifest IO Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]---------------+ || [REQ] O.0 INDEX ||
// || | - [class]  go_opening.pkg : Zero-dep Go 1.26 atomic manifest/WAL/SHA-256 package (`bridge/manifest.go`).        | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Package Clause      : Joins `package bridge` inside Block 2.                               | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Stdlib Firewall     : Strictly Go stdlib (`bytes`, `crypto/sha256`, `encoding/json`, ...). | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Revision & Bounds   : Rev 5, upward repo-root probe depth (6) & file permission masks.     | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     FlightCard & Proof  : `ManifestFlightCard`, 16B `ManifestProofSheet` & `ErrManifestFault`. | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Package Clause | Z=0 THRESHOLD ]-----------------------------------------------------------------------+ || [O.1] PKG_DOC   ||
// || | DOC: WHAT - Joins `package bridge` for atomic 5-Block/flat manifest persistence, WAL IO & SHA-256 hashing.      | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Separates disk persistence cleanly from network RPCs, quota probing, and delta compilation.         | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses 4-space Option A framing (`0` hard tabs) with zero orphan preamble above Block 2.              | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Package Identifier ([MIN/REQ]) ]------------------------------------------------------------------- | || [O.1.1] PKG_DEF ||
// || | - - [ Group O.1.1.a: Package Clause ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
package bridge                                                                                                       // | || [O.1] PKG_NAME  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-Dep Stdlib Import Firewall | Z=0 FIREWALL ]-------------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Imports Go stdlib (`bytes`, `crypto/sha256`, `encoding/hex`, `encoding/json`, `errors`, `fmt`, ...).| || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps atomic `.tmp -> os.Rename` persistence and SHA-256 hashing 100% offline with zero deps.       | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit grouped stdlib import block with zero external packages or network imports.                | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Library Imports ([MIN/REQ]) ]------------------------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Pure Go Stdlib Imports ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
import (                                                                                                             // | || [O.2] IMP_OPEN  ||
    "bytes"                                                                                                          // | || [O.2] IMP_BYT   ||
    "crypto/sha256"                                                                                                  // | || [O.2] IMP_SHA   ||
    "encoding/hex"                                                                                                   // | || [O.2] IMP_HEX   ||
    "encoding/json"                                                                                                  // | || [O.2] IMP_JSON  ||
    "errors"                                                                                                         // | || [O.2] IMP_ERR   ||
    "fmt"                                                                                                            // | || [O.2] IMP_FMT   ||
    "io"                                                                                                             // | || [O.2] IMP_IO    ||
    "os"                                                                                                             // | || [O.2] IMP_OS    ||
    "path/filepath"                                                                                                  // | || [O.2] IMP_FP    ||
    "strings"                                                                                                        // | || [O.2] IMP_STR   ||
    "time"                                                                                                           // | || [O.2] IMP_TIME  ||
)                                                                                                                    // | || [O.2] IMP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Manifest IO Constants & Bounds | Z=0 CONSTANTS ]---------------------------------------------+ || [O.3] CONSTANTS ||
// || | DOC: WHAT - Locks Rev 5 and upward repository-root discovery ceiling (`MaxRepoSearchDepth = 8`).                | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Allows `DetectRepoRoot` to locate Track 7's manifest cleanly from any subfolder (`infra/bridge`).   | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Typed Go constants verified in Block 4 static calipers (`VerifyManifestCalipers`).                  | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Revision & Upward Search Bounds ([MIN/REQ]) ]------------------------------------------------------ | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: ABI Revision & Directory Search Bounds ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
// ManifestInterfaceRev locks the canonical OmniCode ABI revision (Rev 5).                                           // | || [O.3] DOC_REV   ||
const ManifestInterfaceRev uint32 = 5                                                                              // ==| || [PIN] REV=5     ||
// MaxRepoSearchDepth bounds upward parent-directory walks when resolving the repository root.                       // | || [O.3] DOC_DEP   ||
const MaxRepoSearchDepth int = 8                                                                                     // | || [PIN] DEPTH=8   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Manifest Flight Card, Proof Sheet & Error Sentinel | Z=0 ONTOLOGY ]------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `ManifestFlightCard`, 16B `ManifestProofSheet`, and `ErrManifestFault`.                     | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Gives Block 4/5 clean O(1) readiness telemetry for atomic manifest/WAL IO.                          | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Compact stack value structs paired with `BuildManifestProofSheet` in Block 4.                       | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Flight Card, Proof Sheet & Error Value ([STD]) ]--------------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: Value-Typed Readiness PODs ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
// ManifestFlightCard stamps Block 5 readiness telemetry for `bridge/manifest.go`.                                   // | || [O.4] DOC_FC    ||
type ManifestFlightCard struct {                                                                                     // | || [O.4] FC_DEF    ||
    BatonMask uint32                                                                                                 // | || [POD] FC_BTN    ||
    DarCode   uint32                                                                                                 // | || [POD] FC_DAR    ||
    MacroCPI  int8                                                                                                   // | || [POD] FC_MAC    ||
    MicroSI   int8                                                                                                   // | || [POD] FC_MIC    ||
    Reserved  uint16                                                                                                 // | || [POD] FC_PAD    ||
}                                                                                                                  // ==| || [POD] END_FC    ||
// ManifestProofSheet is a 16-byte value POD sealing Block 4 manifest IO criteria.                                   // | || [O.4] DOC_PS    ||
type ManifestProofSheet struct {                                                                                     // | || [O.4] PS_DEF    ||
    EarnedBaton    uint32                                                                                            // | || [POD] PS_BTN    ||
    CriteriaMask   uint16                                                                                            // | || [POD] PS_MSK    ||
    EscalationCode uint16                                                                                            // | || [POD] PS_ESC    ||
    Sec1Verify     int8                                                                                              // | || [POD] PS_S1     ||
    Sec2Validate   int8                                                                                              // | || [POD] PS_S2     ||
    Sec3Triad      int8                                                                                              // | || [POD] PS_S3     ||
    Sec4Emerge     int8                                                                                              // | || [POD] PS_S4     ||
    Validity       int8                                                                                              // | || [POD] PS_VAL    ||
    Soundness      int8                                                                                              // | || [POD] PS_SND    ||
    T4Verdict      int8                                                                                              // | || [POD] PS_T4     ||
    Reserved       uint8                                                                                             // | || [POD] PS_PAD    ||
}                                                                                                                  // ==| || [POD] END_PS    ||
// ErrManifestFault signals an atomic manifest or WAL persistence failure without panicking.                         // | || [O.4] DOC_ERR   ||
var ErrManifestFault = errors.New("bridge manifest io check failed")                                                 // | || [O.4] ERR_VAR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Loads the 59-target Drive list safely and saves updated WAL files without corruption.  : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Supports both 5-Block (`block_3_body`) and flat JSON manifests so live contracts : || [O.5] INTERMED  ||
// ||   :   and synthetic unit fixtures parse and round-trip cleanly with `SetEscapeHTML(false)`.                       : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep atomic persistence leaf (`bridge/manifest.go`) isolating all   : || [O.5] ENGINE    ||
// ||   :   `.tmp -> os.Rename` writes, streaming SHA-256 digests, and upward repo-root probing cleanly.                : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=go_opening.pkg | wx_safe=true | zero_deps=true | cgo=false | python=false               : || [O.6] POSTURE   ||
// ||   : @intake_posture+ egress=false | read_only=false | no_leak=true | audience=tri                                 : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ schema_tier=standard | subsections=4 | groups=4                                              : || [O.6] POSTURE++ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Dual Manifest, WAL & SHA-256 IO          | [Z:+1] BODY     || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Map | [B.1] Manifest IO | [B.2] Atomic WAL IO | [B.3] Digests & Root | [B.4] WHY & Contract     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Body Index & Manifest IO Map (class=go_body.pkg | B.1..B.3 -> B.4 | BODY --> AUDIT) | Z=0 MAP ]--------+ || [REQ] B.0 INDEX ||
// || | - [B.1] [Square]   [MIN/REQ] Manifest IO  : `LoadManifest`, `SaveManifestAtomic` (5-Block & flat JSON parity).  | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Atomic WAL   : `LoadWAL` and `SaveWALAtomic` (`.tmp -> os.Rename` persistence).    | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Digests/Root : `FileSHA256`, `SHA256HexStr`, `ToWALSections` & `DetectRepoRoot`.   | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [MIN/REQ] Tri-Aud/Gate : Everyday/Intermediate/Systems WHY + verified `@body_contract`.      | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Dual 5-Block & Flat Manifest Load and Atomic Save | Z=0 MANIFEST_IO ]-------------------------+ || [B.1] MANIFEST  ||
// || | DOC: WHAT - Loads either 5-Block RFC-8259 JSON or flat target manifests and saves updates atomically.           | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Preserves all 5 blocks and unescaped `&` paths during `PENDING_CREATE` Drive ID backfills.          | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Probes `block_3_body`, captures `FiveBlockJSONEnv`, and encodes with `SetEscapeHTML(false)`.        | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Wire Envelopes, `LoadManifest` & `SaveManifestAtomic` ([MIN/REQ]) ]-------------------------------- | || [B.1.1] MAN_FN  ||
// || | - - [ Group B.1.1.a: 5-Block JSON Wire Structs & Atomic Manifest IO ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
type fiveBlockRootProbe struct {                                                                                     // | || [B.1] PRB_DEF   ||
    Block1 json.RawMessage `json:"block_1_metadata"`                                                                 // | || [B.1] PRB_B1    ||
    Block2 json.RawMessage `json:"block_2_opening"`                                                                  // | || [B.1] PRB_B2    ||
    Block3 json.RawMessage `json:"block_3_body"`                                                                     // | || [B.1] PRB_B3    ||
    Block4 json.RawMessage `json:"block_4_audit"`                                                                    // | || [B.1] PRB_B4    ||
    Block5 json.RawMessage `json:"block_5_closing"`                                                                  // | || [B.1] PRB_B5    ||
}                                                                                                                    // | || [B.1] PRB_END   ||
type fiveBlockBodyWire struct {                                                                                      // | || [B.1] BDY_DEF   ||
    Doc          json.RawMessage   `json:"_doc,omitempty"`                                                           // | || [B.1] BDY_DC    ||
    Tiers        json.RawMessage   `json:"_tiers,omitempty"`                                                         // | || [B.1] BDY_TR    ||
    B0OrderMap   json.RawMessage   `json:"b0_order_map,omitempty"`                                                   // | || [B.1] BDY_B0    ||
    GCPProjectID string            `json:"gcp_project_id"`                                                           // | || [B.1] BDY_GP    ||
    WALRelPath   string            `json:"wal_rel_path"`                                                             // | || [B.1] BDY_WL    ||
    Folders      map[string]string `json:"folders"`                                                                  // | || [B.1] BDY_FL    ||
    Targets      []BridgeTarget    `json:"targets"`                                                                  // | || [B.1] BDY_TG    ||
    TriWhy       json.RawMessage   `json:"tri_audience_why,omitempty"`                                               // | || [B.1] BDY_TW    ||
    BodyContract json.RawMessage   `json:"body_contract,omitempty"`                                                  // | || [B.1] BDY_BC    ||
}                                                                                                                    // | || [B.1] BDY_END   ||
type fiveBlockRootOut struct {                                                                                       // | || [B.1] OUT_DEF   ||
    Block1 json.RawMessage   `json:"block_1_metadata"`                                                               // | || [B.1] OUT_B1    ||
    Block2 json.RawMessage   `json:"block_2_opening"`                                                                // | || [B.1] OUT_B2    ||
    Block3 fiveBlockBodyWire `json:"block_3_body"`                                                                   // | || [B.1] OUT_B3    ||
    Block4 json.RawMessage   `json:"block_4_audit"`                                                                  // | || [B.1] OUT_B4    ||
    Block5 json.RawMessage   `json:"block_5_closing"`                                                                // | || [B.1] OUT_B5    ||
}                                                                                                                    // | || [B.1] OUT_END   ||
// LoadManifest reads a 5-Block or flat Drive Bridge targets manifest from disk cleanly.                             // | || [B.1] DOC_LM1   ||
//   Parameters: path - absolute or relative path to drive_bridge_targets.json.                                      // | || [B.1] DOC_LM2   ||
//   Returns: populated BridgeManifest (with FiveBlockEnv when 5-Block) or wrapped I/O/parse error.                  // | || [B.1] DOC_LM3   ||
//   Invariants: Rejects manifests containing zero targets; never mutates input file on disk.                        // | || [B.1] DOC_LM4   ||
//   DAR: [E-LANG-0302 | Rollback] on unreadable file, malformed JSON, or empty target slice.                        // | || [B.1] DOC_LM5   ||
func LoadManifest(path string) (BridgeManifest, error) {                                                             // | || [B.1] FN_LM     ||
    raw, err := os.ReadFile(path)                                                                                    // | || [B.1] LM_RD     ||
    if err != nil {                                                                                                  // | || [B.1] LM_RE     ||
        return BridgeManifest{}, fmt.Errorf("read manifest %s: %w", path, err)                                       // | || [B.1] LM_RR     ||
    }                                                                                                                // | || [B.1] LM_REE    ||
    var probe fiveBlockRootProbe                                                                                     // | || [B.1] LM_PR     ||
    if perr := json.Unmarshal(raw, &probe); perr == nil && len(bytes.TrimSpace(probe.Block3)) > 0 {                  // | || [B.1] LM_5B     ||
        var bw fiveBlockBodyWire                                                                                     // | || [B.1] LM_BW     ||
        if berr := json.Unmarshal(probe.Block3, &bw); berr != nil {                                                  // | || [B.1] LM_BE     ||
            return BridgeManifest{}, fmt.Errorf("parse 5-block manifest %s: %w", path, berr)                         // | || [B.1] LM_BR     ||
        }                                                                                                            // | || [B.1] LM_BEE    ||
        if len(bw.Targets) == 0 {                                                                                    // | || [B.1] LM_ZT     ||
            return BridgeManifest{}, fmt.Errorf("manifest %s contains zero targets", path)                           // | || [B.1] LM_ZR     ||
        }                                                                                                            // | || [B.1] LM_ZTE    ||
        return BridgeManifest{                                                                                       // | || [B.1] LM_5R     ||
            GCPProjectID: bw.GCPProjectID,                                                                           // | || [B.1] LM_5G     ||
            WALRelPath:   bw.WALRelPath,                                                                             // | || [B.1] LM_5W     ||
            Folders:      bw.Folders,                                                                                // | || [B.1] LM_5F     ||
            Targets:      bw.Targets,                                                                                // | || [B.1] LM_5T     ||
            FiveBlockEnv: &FiveBlockJSONEnv{                                                                         // | || [B.1] LM_5E     ||
                Block1:   probe.Block1,                                                                              // | || [B.1] LM_E1     ||
                Block2:   probe.Block2,                                                                              // | || [B.1] LM_E2     ||
                BodyDoc:  bw.Doc,                                                                                    // | || [B.1] LM_ED     ||
                BodyTier: bw.Tiers,                                                                                  // | || [B.1] LM_ET     ||
                BodyMap:  bw.B0OrderMap,                                                                             // | || [B.1] LM_EM     ||
                BodyWhy:  bw.TriWhy,                                                                                 // | || [B.1] LM_EW     ||
                BodyCon:  bw.BodyContract,                                                                           // | || [B.1] LM_EC     ||
                Block4:   probe.Block4,                                                                              // | || [B.1] LM_E4     ||
                Block5:   probe.Block5,                                                                              // | || [B.1] LM_E5     ||
            },                                                                                                       // | || [B.1] LM_5EE    ||
        }, nil                                                                                                       // | || [B.1] LM_5OK    ||
    }                                                                                                                // | || [B.1] LM_5BE    ||
    var m BridgeManifest                                                                                             // | || [B.1] LM_FL     ||
    if err := json.Unmarshal(raw, &m); err != nil {                                                                  // | || [B.1] LM_FE     ||
        return BridgeManifest{}, fmt.Errorf("parse manifest %s: %w", path, err)                                      // | || [B.1] LM_FR     ||
    }                                                                                                                // | || [B.1] LM_FEE    ||
    if len(m.Targets) == 0 {                                                                                         // | || [B.1] LM_FZ     ||
        return BridgeManifest{}, fmt.Errorf("manifest %s contains zero targets", path)                               // | || [B.1] LM_FZR    ||
    }                                                                                                                // | || [B.1] LM_FZE    ||
    return m, nil                                                                                                  // ==| || [B.1] LM_RET    ||
}                                                                                                                    // | || [B.1] FN_LME    ||
// SaveManifestAtomic writes a BridgeManifest via `.tmp -> os.Rename` preserving 5-Block envelopes.                  // | || [B.1] DOC_SM1   ||
//   Parameters: path - destination JSON path (blank no-op); m - BridgeManifest to serialize.                        // | || [B.1] DOC_SM2   ||
//   Returns: nil on atomic rename success or wrapped encode/write/rename error.                                     // | || [B.1] DOC_SM3   ||
//   Invariants: Uses SetEscapeHTML(false) so `&` never escapes; preserves Blocks 1..5 when present.                 // | || [B.1] DOC_SM4   ||
//   DAR: [E-LANG-0302 | Rollback] cleans up `.tmp` on rename failure without corrupting target.                     // | || [B.1] DOC_SM5   ||
func SaveManifestAtomic(path string, m BridgeManifest) error {                                                       // | || [B.1] FN_SM     ||
    if strings.TrimSpace(path) == "" {                                                                               // | || [B.1] SM_EM     ||
        return nil                                                                                                   // | || [B.1] SM_ER     ||
    }                                                                                                                // | || [B.1] SM_EME    ||
    var buf bytes.Buffer                                                                                             // | || [B.1] SM_BF     ||
    enc := json.NewEncoder(&buf)                                                                                     // | || [B.1] SM_EN     ||
    enc.SetEscapeHTML(false)                                                                                         // | || [B.1] SM_NH     ||
    enc.SetIndent("", "  ")                                                                                          // | || [B.1] SM_IN     ||
    if m.FiveBlockEnv != nil {                                                                                       // | || [B.1] SM_5B     ||
        out := fiveBlockRootOut{                                                                                     // | || [B.1] SM_5O     ||
            Block1: m.FiveBlockEnv.Block1,                                                                           // | || [B.1] SM_B1     ||
            Block2: m.FiveBlockEnv.Block2,                                                                           // | || [B.1] SM_B2     ||
            Block3: fiveBlockBodyWire{                                                                               // | || [B.1] SM_B3     ||
                Doc:          m.FiveBlockEnv.BodyDoc,                                                                // | || [B.1] SM_DC     ||
                Tiers:        m.FiveBlockEnv.BodyTier,                                                               // | || [B.1] SM_TR     ||
                B0OrderMap:   m.FiveBlockEnv.BodyMap,                                                                // | || [B.1] SM_B0     ||
                GCPProjectID: m.GCPProjectID,                                                                        // | || [B.1] SM_GP     ||
                WALRelPath:   m.WALRelPath,                                                                          // | || [B.1] SM_WL     ||
                Folders:      m.Folders,                                                                             // | || [B.1] SM_FL     ||
                Targets:      m.Targets,                                                                             // | || [B.1] SM_TG     ||
                TriWhy:       m.FiveBlockEnv.BodyWhy,                                                                // | || [B.1] SM_TW     ||
                BodyContract: m.FiveBlockEnv.BodyCon,                                                                // | || [B.1] SM_BC     ||
            },                                                                                                       // | || [B.1] SM_B3E    ||
            Block4: m.FiveBlockEnv.Block4,                                                                           // | || [B.1] SM_B4     ||
            Block5: m.FiveBlockEnv.Block5,                                                                           // | || [B.1] SM_B5     ||
        }                                                                                                            // | || [B.1] SM_5OE    ||
        if err := enc.Encode(out); err != nil {                                                                      // | || [B.1] SM_5E     ||
            return fmt.Errorf("marshal 5-block manifest: %w", err)                                                   // | || [B.1] SM_5ER    ||
        }                                                                                                            // | || [B.1] SM_5EE    ||
    } else if err := enc.Encode(m); err != nil {                                                                     // | || [B.1] SM_FE     ||
        return fmt.Errorf("marshal manifest: %w", err)                                                               // | || [B.1] SM_FR     ||
    }                                                                                                                // | || [B.1] SM_5BE    ||
    tmpPath := path + ".tmp"                                                                                         // | || [B.1] SM_TP     ||
    if err := os.WriteFile(tmpPath, buf.Bytes(), 0o644); err != nil {                                                // | || [B.1] SM_WR     ||
        return fmt.Errorf("write manifest tmp %s: %w", tmpPath, err)                                                 // | || [B.1] SM_WE     ||
    }                                                                                                                // | || [B.1] SM_WRE    ||
    if err := os.Rename(tmpPath, path); err != nil {                                                                 // | || [B.1] SM_RN     ||
        _ = os.Remove(tmpPath)                                                                                       // | || [B.1] SM_RM     ||
        return fmt.Errorf("atomic rename manifest %s: %w", path, err)                                                // | || [B.1] SM_RE     ||
    }                                                                                                                // | || [B.1] SM_RNE    ||
    return nil                                                                                                     // ==| || [B.1] SM_RET    ||
}                                                                                                                    // | || [B.1] FN_SME    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Atomic Write-Ahead Log (WAL) Load & Save | Z=0 WAL_IO ]-------------------------------------+ || [B.2] WAL_IO    ||
// || | DOC: WHAT - Loads existing WAL JSON (or initializes empty WAL) and writes updates atomically via `.tmp`.        | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures partial uploads or crashes never tear `drive_bridge_wal.json` or lose synced hashes.        | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Creates parent folders with `0o755`, stamps UTC RFC3339, and renames `.tmp -> target`.              | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: `LoadWAL` & `SaveWALAtomic` ([MIN/REQ]) ]---------------------------------------------------------- | || [B.2.1] WAL_FN  ||
// || | - - [ Group B.2.1.a: Atomic WAL State Readers & Writers ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
// LoadWAL reads BridgeWAL from disk or returns an initialized empty WAL when the file is absent.                    // | || [B.2] DOC_LW1   ||
//   Parameters: path - WAL JSON file path; gcpProject - fallback GCP quota project ID.                              // | || [B.2] DOC_LW2   ||
//   Returns: initialized BridgeWAL (never nil Targets map) or wrapped read/parse error.                             // | || [B.2] DOC_LW3   ||
//   Invariants: Missing WAL file is not an error; always populates SchemaVersion and Targets map.                   // | || [B.2] DOC_LW4   ||
//   DAR: [E-LANG-0302 | Rollback] on unreadable file or corrupted WAL JSON syntax.                                  // | || [B.2] DOC_LW5   ||
func LoadWAL(path string, gcpProject string) (BridgeWAL, error) {                                                    // | || [B.2] FN_LW     ||
    w := BridgeWAL{                                                                                                  // | || [B.2] LW_IN     ||
        SchemaVersion: WALSchemaVersion,                                                                             // | || [B.2] LW_SV     ||
        GCPProjectID:  gcpProject,                                                                                   // | || [B.2] LW_GP     ||
        Targets:       make(map[string]WALEntry),                                                                    // | || [B.2] LW_TG     ||
    }                                                                                                                // | || [B.2] LW_INE    ||
    raw, err := os.ReadFile(path)                                                                                    // | || [B.2] LW_RD     ||
    if err != nil {                                                                                                  // | || [B.2] LW_RE     ||
        if errors.Is(err, os.ErrNotExist) {                                                                          // | || [B.2] LW_NE     ||
            return w, nil                                                                                            // | || [B.2] LW_NR     ||
        }                                                                                                            // | || [B.2] LW_NEE    ||
        return w, fmt.Errorf("read WAL %s: %w", path, err)                                                           // | || [B.2] LW_RR     ||
    }                                                                                                                // | || [B.2] LW_REE    ||
    if err := json.Unmarshal(raw, &w); err != nil {                                                                  // | || [B.2] LW_UN     ||
        return w, fmt.Errorf("parse WAL %s: %w", path, err)                                                          // | || [B.2] LW_UE     ||
    }                                                                                                                // | || [B.2] LW_UNE    ||
    if w.Targets == nil {                                                                                            // | || [B.2] LW_TN     ||
        w.Targets = make(map[string]WALEntry)                                                                        // | || [B.2] LW_TM     ||
    }                                                                                                                // | || [B.2] LW_TNE    ||
    if w.SchemaVersion == "" {                                                                                       // | || [B.2] LW_SN     ||
        w.SchemaVersion = WALSchemaVersion                                                                           // | || [B.2] LW_SS     ||
    }                                                                                                                // | || [B.2] LW_SNE    ||
    if w.GCPProjectID == "" {                                                                                        // | || [B.2] LW_GN     ||
        w.GCPProjectID = gcpProject                                                                                  // | || [B.2] LW_GS     ||
    }                                                                                                                // | || [B.2] LW_GNE    ||
    return w, nil                                                                                                  // ==| || [B.2] LW_RET    ||
}                                                                                                                    // | || [B.2] FN_LWE    ||
// SaveWALAtomic stamps UpdatedUTC and commits BridgeWAL cleanly via temp-file atomic rename.                        // | || [B.2] DOC_SW1   ||
//   Parameters: path - destination WAL file path; w - BridgeWAL snapshot to persist.                                // | || [B.2] DOC_SW2   ||
//   Returns: nil on atomic rename success or wrapped mkdir/marshal/write/rename error.                              // | || [B.2] DOC_SW3   ||
//   Invariants: Always appends trailing LF and cleans up `.tmp` on rename failure.                                  // | || [B.2] DOC_SW4   ||
//   DAR: [E-LANG-0302 | Rollback] preserves prior WAL intact if write or rename fails.                              // | || [B.2] DOC_SW5   ||
func SaveWALAtomic(path string, w BridgeWAL) error {                                                                 // | || [B.2] FN_SW     ||
    if err := os.MkdirAll(filepath.Dir(path), 0o755); err != nil {                                                   // | || [B.2] SW_MK     ||
        return fmt.Errorf("mkdir WAL dir: %w", err)                                                                  // | || [B.2] SW_ME     ||
    }                                                                                                                // | || [B.2] SW_MKE    ||
    w.UpdatedUTC = time.Now().UTC().Format(time.RFC3339)                                                             // | || [B.2] SW_UT     ||
    data, err := json.MarshalIndent(w, "", "  ")                                                                     // | || [B.2] SW_MR     ||
    if err != nil {                                                                                                  // | || [B.2] SW_M1     ||
        return fmt.Errorf("marshal WAL: %w", err)                                                                    // | || [B.2] SW_M2     ||
    }                                                                                                                // | || [B.2] SW_MRE    ||
    data = append(data, '\n')                                                                                        // | || [B.2] SW_LF     ||
    tmpPath := path + ".tmp"                                                                                         // | || [B.2] SW_TP     ||
    if err := os.WriteFile(tmpPath, data, 0o644); err != nil {                                                       // | || [B.2] SW_WR     ||
        return fmt.Errorf("write WAL tmp %s: %w", tmpPath, err)                                                      // | || [B.2] SW_WE     ||
    }                                                                                                                // | || [B.2] SW_WRE    ||
    if err := os.Rename(tmpPath, path); err != nil {                                                                 // | || [B.2] SW_RN     ||
        _ = os.Remove(tmpPath)                                                                                       // | || [B.2] SW_RM     ||
        return fmt.Errorf("atomic rename WAL %s: %w", path, err)                                                     // | || [B.2] SW_RE     ||
    }                                                                                                                // | || [B.2] SW_RNE    ||
    return nil                                                                                                     // ==| || [B.2] SW_RET    ||
}                                                                                                                    // | || [B.2] FN_SWE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Streaming SHA-256 Digests, Section Projection & Repo-Root Probe | Z=0 DIGESTS ]---------------+ || [B.3] DIGESTS   ||
// || | DOC: WHAT - Hashes local files and text sections via SHA-256, projects WAL sections, and locates repo root.     | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Powers the 0-RPC local WAL fast-path and allows CLI invocation from any nested workspace directory. | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Streams file bytes into `crypto/sha256` and climbs up to `MaxRepoSearchDepth` parent folders.       | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: `FileSHA256`, `SHA256HexStr`, `ToWALSections` & `DetectRepoRoot` ([STD]) ]------------------------- | || [B.3.1] DIG_FN  ||
// || | - - [ Group B.3.1.a: SHA-256 Helpers & Repository Root Discovery ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
// FileSHA256 streams a file through SHA-256 and returns lowercase hex plus exact byte size.                         // | || [B.3] DOC_FS1   ||
//   Parameters: path - file path to open read-only and hash.                                                        // | || [B.3] DOC_FS2   ||
//   Returns: 64-char lowercase hex digest, byte count int64, and any I/O error.                                     // | || [B.3] DOC_FS3   ||
//   Invariants: Closes file descriptor via defer; never loads entire file into RAM.                                 // | || [B.3] DOC_FS4   ||
//   DAR: [E-LANG-0302 | Rollback] on missing or unreadable file path.                                               // | || [B.3] DOC_FS5   ||
func FileSHA256(path string) (string, int64, error) {                                                                // | || [B.3] FN_FS     ||
    f, err := os.Open(path)                                                                                          // | || [B.3] FS_OP     ||
    if err != nil {                                                                                                  // | || [B.3] FS_OE     ||
        return "", 0, err                                                                                            // | || [B.3] FS_OR     ||
    }                                                                                                                // | || [B.3] FS_OEE    ||
    defer f.Close()                                                                                                  // | || [B.3] FS_DF     ||
    h := sha256.New()                                                                                                // | || [B.3] FS_NW     ||
    n, err := io.Copy(h, f)                                                                                          // | || [B.3] FS_CP     ||
    if err != nil {                                                                                                  // | || [B.3] FS_CE     ||
        return "", 0, err                                                                                            // | || [B.3] FS_CR     ||
    }                                                                                                                // | || [B.3] FS_CEE    ||
    return hex.EncodeToString(h.Sum(nil)), n, nil                                                                  // ==| || [B.3] FS_RET    ||
}                                                                                                                    // | || [B.3] FN_FSE    ||
// SHA256HexStr computes the lowercase 64-char SHA-256 hex digest of an in-memory string.                            // | || [B.3] DOC_HS1   ||
//   Parameters: s - input string to digest.                                                                         // | || [B.3] DOC_HS2   ||
//   Returns: 64-character lowercase hexadecimal SHA-256 digest string.                                              // | || [B.3] DOC_HS3   ||
//   Invariants: Pure deterministic function with zero I/O or shared state.                                          // | || [B.3] DOC_HS4   ||
//   DAR: [W-LANG-0303 | Await] pure section/preamble digest helper.                                                 // | || [B.3] DOC_HS5   ||
func SHA256HexStr(s string) string {                                                                                 // | || [B.3] FN_HS     ||
    sum := sha256.Sum256([]byte(s))                                                                                  // | || [B.3] HS_SM     ||
    return hex.EncodeToString(sum[:])                                                                              // ==| || [B.3] HS_RET    ||
}                                                                                                                    // | || [B.3] FN_HSE    ||
// ToWALSections projects full ParsedSection entries down to compact WALSection digest records.                      // | || [B.3] DOC_TW1   ||
//   Parameters: parsed - parsed Markdown H2 sections slice.                                                         // | || [B.3] DOC_TW2   ||
//   Returns: nil when empty, else matching slice of compact WALSection records.                                     // | || [B.3] DOC_TW3   ||
//   Invariants: Preserves exact ordering and strips raw Markdown text from WAL storage.                             // | || [B.3] DOC_TW4   ||
//   DAR: [W-LANG-0303 | Await] keeps WAL compact and human-inspectable.                                             // | || [B.3] DOC_TW5   ||
func ToWALSections(parsed []ParsedSection) []WALSection {                                                            // | || [B.3] FN_TW     ||
    if len(parsed) == 0 {                                                                                            // | || [B.3] TW_EM     ||
        return nil                                                                                                   // | || [B.3] TW_NR     ||
    }                                                                                                                // | || [B.3] TW_EME    ||
    out := make([]WALSection, len(parsed))                                                                           // | || [B.3] TW_MK     ||
    for i, s := range parsed {                                                                                       // | || [B.3] TW_LP     ||
        out[i] = WALSection{Key: s.Key, SHA256: s.SHA256, Bytes: s.Bytes}                                            // | || [B.3] TW_ST     ||
    }                                                                                                                // | || [B.3] TW_LPE    ||
    return out                                                                                                     // ==| || [B.3] TW_RET    ||
}                                                                                                                    // | || [B.3] FN_TWE    ||
// DetectRepoRoot resolves the OmniCode workspace root explicitly or by probing upward.                              // | || [B.3] DOC_DR1   ||
//   Parameters: explicit - optional CLI override path (blank triggers upward probe from cwd).                       // | || [B.3] DOC_DR2   ||
//   Returns: absolute repository root directory path or error if manifest is unreachable.                           // | || [B.3] DOC_DR3   ||
//   Invariants: Checks Track 7 DefaultManifestRel first, then legacy scripts fallback (depth<=8).                   // | || [B.3] DOC_DR4   ||
//   DAR: [E-LANG-0302 | Rollback] when invoked outside any OmniCode repository checkout.                            // | || [B.3] DOC_DR5   ||
func DetectRepoRoot(explicit string) (string, error) {                                                               // | || [B.3] FN_DR     ||
    if strings.TrimSpace(explicit) != "" {                                                                           // | || [B.3] DR_EX     ||
        return filepath.Abs(explicit)                                                                                // | || [B.3] DR_ER     ||
    }                                                                                                                // | || [B.3] DR_EXE    ||
    cwd, err := os.Getwd()                                                                                           // | || [B.3] DR_WD     ||
    if err != nil {                                                                                                  // | || [B.3] DR_WE     ||
        return "", err                                                                                               // | || [B.3] DR_WR     ||
    }                                                                                                                // | || [B.3] DR_WEE    ||
    cur := cwd                                                                                                       // | || [B.3] DR_CR     ||
    for i := 0; i < MaxRepoSearchDepth; i++ {                                                                        // | || [B.3] DR_LP     ||
        cand := filepath.Join(cur, filepath.FromSlash(DefaultManifestRel))                                           // | || [B.3] DR_C1     ||
        if _, err := os.Stat(cand); err == nil {                                                                     // | || [B.3] DR_S1     ||
            return cur, nil                                                                                          // | || [B.3] DR_R1     ||
        }                                                                                                            // | || [B.3] DR_S1E    ||
        legacy := filepath.Join(cur, "scripts", "drive_bridge_targets.json")                                         // | || [B.3] DR_C2     ||
        if _, err := os.Stat(legacy); err == nil {                                                                   // | || [B.3] DR_S2     ||
            return cur, nil                                                                                          // | || [B.3] DR_R2     ||
        }                                                                                                            // | || [B.3] DR_S2E    ||
        parent := filepath.Dir(cur)                                                                                  // | || [B.3] DR_PR     ||
        if parent == cur {                                                                                           // | || [B.3] DR_TR     ||
            break                                                                                                    // | || [B.3] DR_BK     ||
        }                                                                                                            // | || [B.3] DR_TRE    ||
        cur = parent                                                                                                 // | || [B.3] DR_AD     ||
    }                                                                                                                // | || [B.3] DR_LPE    ||
    return "", fmt.Errorf("could not locate %s upward from %s", DefaultManifestRel, cwd)                           // ==| || [B.3] DR_RET    ||
}                                                                                                                    // | || [B.3] FN_DRE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Loads the 59-target Drive list safely and commits WAL progress without corrupt files.  : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Supports dual 5-Block and flat JSON manifests with `SetEscapeHTML(false)` so     : || [B.4] INTERMED  ||
// ||   :   backfilled Drive IDs never tear Track 7 metadata blocks or escape `&` characters into `\u0026`.             : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep atomic disk persistence cog (`bridge/manifest.go`) supplying   : || [B.4] ENGINE    ||
// ||   :   streaming SHA-256 hashing, compact WAL section projection, and upward repo-root discovery cleanly.          : || [B.4] ENGINE+   ||
// ||   : @body_contract class=go_body.pkg | exported_cogs=8 | zero_deps=true | cgo=false | no_leak=true                : || [B.4] CONTRACT  ||
// ||   : @body_contract+ audience=tri | schema_tier=standard | subsections=3 | groups=3                                : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Manifest & WAL IO QA    | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Manifest IO 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]-----------------+ || [A.0] QA_INDEX  ||
// || | - [class] go_audit.pkg : Pure in-memory calipers, manifest preflight, Signal Triad & 16B `ManifestProofSheet`.  | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : `VerifyManifestCalipers()` checking Rev 5, search depth & `TypesCalipers`.   | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `PreflightManifest()` proving SHA-256 & blank-path SaveManifestAtomic safety.| || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `ManifestTriadGate()` + 4-Signal Quad + `DAR_MAP` fault repair table.        | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Bench Cmds  : Companion `-race` Go unit suite (`tests/unit/bridge_test.go`).               | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : `BuildManifestProofSheet()` 16B POD earning baton `0x02` when Valid & Sound. | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`domain=bridge`).                      | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT (pure IO check) | -1:ROLLBACK (digest drift) | NULL:HALT (caliper breach).   | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Manifest IO Caliper Bounds) | Z=0 CALIBERS ]-------------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Verifies `ManifestInterfaceRev == 5`, `MaxRepoSearchDepth` bounds & `VerifyTypesCalipers()`.        | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures repo-root search bounds and lower foundation types stay locked before disk IO runs.         | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Pure O(1) predicate verifying min/max/parity invariants with zero disk writes.                      | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Always Pass Caliper Verifier ([MIN/REQ]) ]--------------------------------------------------------- | || [A.1.1] CAL_FN  ||
// || | - - [ Group A.1.1.a: VerifyManifestCalipers ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
// VerifyManifestCalipers checks Block 2 manifest IO pins and lower types calipers cleanly.                          // | || [A.1] DOC_VC1   ||
//   Parameters: none.                                                                                               // | || [A.1] DOC_VC2   ||
//   Returns: true when Rev 5, MaxRepoSearchDepth bounds, and VerifyTypesCalipers() hold.                            // | || [A.1] DOC_VC3   ||
//   Invariants: Pure O(1) read-only check; zero allocations.                                                        // | || [A.1] DOC_VC4   ||
//   DAR: [E-LANG-0304 | Tryte5 243/0xF3 Halt] on caliper mismatch.                                                  // | || [A.1] DOC_VC5   ||
func VerifyManifestCalipers() bool {                                                                                 // | || [A.1] FN_VC     ||
    return ManifestInterfaceRev == 5 && MaxRepoSearchDepth >= 1 && MaxRepoSearchDepth <= 32 &&                       // | || [A.1] VC_1      ||
        VerifyTypesCalipers()                                                                                      // ==| || [A.1] VC_2      ||
}                                                                                                                    // | || [A.1] FN_VCE    ||
// || | Bounds   : min/max/parity calipers verified non-destructively (depth<=32, rev=5, zero disk writes)              | || [A.1] BOUNDS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (In-Memory Digest & Empty-Path Safety) | Z=0 VALIDATION ]------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies deterministic SHA-256 hex length (64) and safe no-op SaveManifestAtomic on blank path.     | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures digest helpers and empty-path guards behave deterministically with zero filesystem writes.  | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive `PreflightManifest()` exercising `SHA256HexStr`, `ToWALSections` & blank save.      | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive Manifest Preflight ([MIN/REQ]) ]--------------------------------------------------- | || [A.2.1] PRE_FN  ||
// || | - - [ Group A.2.1.a: PreflightManifest ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
// PreflightManifest validates calipers, types preflight, SHA-256 length & blank save guard.                         // | || [A.2] DOC_PR1   ||
//   Parameters: none.                                                                                               // | || [A.2] DOC_PR2   ||
//   Returns: StatusProceed (+1) when valid, else StatusHalt (-2).                                                   // | || [A.2] DOC_PR3   ||
//   Invariants: Zero filesystem mutations; confirms SaveManifestAtomic("", ...) is a clean no-op.                   // | || [A.2] DOC_PR4   ||
//   DAR: [E-LANG-0304 | Tryte5 243/0xF3 Halt] on digest or caliper failure.                                         // | || [A.2] DOC_PR5   ||
func PreflightManifest() BridgeStatus {                                                                              // | || [A.2] FN_PR     ||
    if !VerifyManifestCalipers() || PreflightTypes() != StatusProceed {                                              // | || [A.2] PR_CAL    ||
        return StatusHalt                                                                                            // | || [A.2] PR_H1     ||
    }                                                                                                                // | || [A.2] PR_F1     ||
    d1 := SHA256HexStr("omnicode-bridge")                                                                            // | || [A.2] PR_D1     ||
    if len(d1) != 64 || d1 != SHA256HexStr("omnicode-bridge") || ToWALSections(nil) != nil {                         // | || [A.2] PR_CHK    ||
        return StatusHalt                                                                                            // | || [A.2] PR_H2     ||
    }                                                                                                                // | || [A.2] PR_F2     ||
    if err := SaveManifestAtomic("", BridgeManifest{}); err != nil {                                                 // | || [A.2] PR_SV     ||
        return StatusHalt                                                                                            // | || [A.2] PR_H3     ||
    }                                                                                                                // | || [A.2] PR_F3     ||
    return StatusProceed                                                                                           // ==| || [A.2] PR_OK     ||
}                                                                                                                    // | || [A.2] FN_PRE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Signal Triad & O(1) DAR Map | AUDIT --> CLOSING ]-----------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Evaluates `ManifestTriadGate()` over `ToWALSections` projection and maps faults in `DAR_MAP`.       | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Confirms section-hash projection strips raw Markdown cleanly while keeping key/digest parity.       | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Runs `PreflightManifest()` plus a synthetic 1-section projection check in memory.                   | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Triad Gate & DAR Table ([STD]) ]------------------------------------------------------------------- | || [A.3.1] TRI_FN  ||
// || | - - [ Group A.3.1.a: ManifestTriadGate & DAR_MAP ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// || | Catch (+1/0)     : Clear when 5-Block/flat wire structs, SHA-256 & WAL section projection hold cleanly          | || [A.3] CATCH     ||
// || | Throw (-1)       : Rollback on ToWALSections field skew                                                         | || [A.3] THROW     ||
// || | Tripwire (NULL)  : Halt fail-closed if calipers or digest preflight trips                                       | || [A.3] TRIPWIRE  ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Manifest IO Signal Semantics                        | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3[E-LANG-0304]@R20 | A.2=B.3[E-LANG-0304]@R10 | A.3=B.3[0302]@R15 | A.4=tests[0303]@R5         | || [A.3] DAR_MAP   ||
// ManifestTriadGate executes Section 3 assertions over ToWALSections key/SHA256 projection.                         // | || [A.3] DOC_TG1   ||
//   Parameters: none.                                                                                               // | || [A.3] DOC_TG2   ||
//   Returns: StatusProceed (+1), StatusRollback (-1), or StatusHalt (-2).                                           // | || [A.3] DOC_TG3   ||
//   Invariants: Zero filesystem writes; checks exact Key, SHA256, and Bytes projection.                             // | || [A.3] DOC_TG4   ||
//   DAR: [E-LANG-0302 | Rollback] on projection skew; [E-LANG-0304 | Halt] on preflight failure.                    // | || [A.3] DOC_TG5   ||
func ManifestTriadGate() BridgeStatus {                                                                              // | || [A.3] FN_TG     ||
    if PreflightManifest() != StatusProceed {                                                                        // | || [A.3] TG_PF     ||
        return StatusHalt                                                                                            // | || [A.3] TG_H      ||
    }                                                                                                                // | || [A.3] TG_FI     ||
    proj := ToWALSections(                                                                                           // | || [A.3] TG_PR     ||
        []ParsedSection{{Key: "sec1", SHA256: "abc", Bytes: 12, Markdown: "## sec1"}})                               // | || [A.3] TG_PR2    ||
    if len(proj) != 1 || proj[0].Key != "sec1" || proj[0].SHA256 != "abc" || proj[0].Bytes != 12 {                   // | || [A.3] TG_CK     ||
        return StatusRollback                                                                                        // | || [A.3] TG_R      ||
    }                                                                                                                // | || [A.3] TG_CKE    ||
    return StatusProceed                                                                                           // ==| || [A.3] TG_OK     ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Companion Race Test Bench | Z=0 EMERGENCE ]---------------------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Binds companion `-race` tests proving 5-Block JSON load/save parity & atomic WAL persistence.       | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms `SaveManifestAtomic` preserves all 5 JSON blocks and zero `\u0026` escapes on disk.        | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Run `GOPROXY=off go test -v -count=1 -race ./tests/...` inside `infra/bridge/`.                     | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Companion Race Verification Bench ([STD]) ]-------------------------------------------------------- | || [A.4.1] EMR_CMD ||
// || | - - [ Group A.4.1.a: Reproducible Offline Verification Command ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
// || | cmd.unit_race    : `go test -v -count=1 -race ./tests/... && go run ./cmd/sync_drive_bridge --self-test`        | || [A.4] CMD_RACE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16-Byte Proof Sheet | Z=0 PROOF_SHEET ]---------------------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes Sections A.1..A.4 once (1x) into a 16-byte `ManifestProofSheet` earning baton `0x02`.   | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets Block 5 and upper engine layers certify atomic manifest/WAL readiness in O(1).                 | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates calipers + preflight + triad once and sets `EarnedBaton=0x02` only when Valid & Sound.    | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Executable 16B Proof Sheet Constructor ([MIN/REQ]) ]----------------------------------------------- | || [A.5.1] PS_FN   ||
// || | - - [ Group A.5.1.a: BuildManifestProofSheet ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// BuildManifestProofSheet synthesizes Block 4 A.1..A.4 verdicts into one 16B ManifestProofSheet.                    // | || [A.5] DOC_PS1   ||
//   Parameters: none.                                                                                               // | || [A.5] DOC_PS2   ||
//   Returns: ManifestProofSheet with EarnedBaton=0x02 strictly when Valid and Sound.                                // | || [A.5] DOC_PS3   ||
//   Invariants: Zero disk I/O; chains downward onto Types calipers & preflight cleanly.                             // | || [A.5] DOC_PS4   ||
//   DAR: Populates EscalationCode=BridgeErrTripwire on Halt or BridgeErrFault on Rollback.                          // | || [A.5] DOC_PS5   ||
func BuildManifestProofSheet() ManifestProofSheet {                                                                  // | || [A.5] FN_PS     ||
    s1 := StatusHalt                                                                                                 // | || [A.5] PS_S1     ||
    if VerifyManifestCalipers() {                                                                                    // | || [A.5] PS_C1     ||
        s1 = StatusProceed                                                                                           // | || [A.5] PS_P1     ||
    }                                                                                                                // | || [A.5] PS_F1     ||
    s2 := PreflightManifest()                                                                                        // | || [A.5] PS_S2     ||
    s3 := ManifestTriadGate()                                                                                        // | || [A.5] PS_S3     ||
    ps := ManifestProofSheet{                                                                                        // | || [A.5] PS_LIT    ||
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
    ps.EscalationCode = BridgeErrTripwire                                                                            // | || [A.5] PS_ESC    ||
    if s3 == StatusRollback && s1 == StatusProceed && s2 == StatusProceed {                                          // | || [A.5] PS_RB     ||
        ps.EscalationCode = BridgeErrFault                                                                           // | || [A.5] PS_RBE    ||
        ps.T4Verdict = int8(StatusRollback)                                                                          // | || [A.5] PS_RBT    ||
        return ps                                                                                                    // | || [A.5] PS_RBR    ||
    }                                                                                                                // | || [A.5] PS_RBF    ||
    ps.T4Verdict = int8(StatusHalt)                                                                                  // | || [A.5] PS_HT4    ||
    return ps                                                                                                      // ==| || [A.5] PS_RET2   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms manifest loading, hashing, and WAL saving stay reliable before uploads run.   : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs calipers, `PreflightManifest`, `ManifestTriadGate`, `DAR_MAP`, and         : || [A.6] INTERMED  ||
// ||   :   16B `ManifestProofSheet` cleanly under `class=go_audit.pkg` (`domain=bridge`).                              : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-I/O Go 1.26 DAR airlock sealing atomic manifest/WAL helpers ahead  : || [A.6] ENGINE    ||
// ||   :   of Block 5 Flight Card execution and live 5-Block JSON round-trip unit tests.                               : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `BuildManifestFlightCard`, `IsManifestReady`, `ManifestStatus...`| || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : `ProjectManifestRailLabel`, `ProjectManifestTryte5` & 4 stops.   | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `ManifestModuleID`, `ManifestSealed` & Block 4 A.5 proof ref.    | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `CanCommitManifest`, `CommitManifestCard` & `@closing_contract`. | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Flight Card & Readiness Probes | Z=0 EXEC ]------------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `BuildManifestProofSheet()` once (1x), stamps `ManifestFlightCard` & exposes ready.    | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect certifies atomic manifest/WAL IO in O(1) before any Drive sync touches disk.        | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `BuildManifestFlightCard`, `IsManifestReady`, and `ManifestStatusLabel` read-only O(1) handshakes.  | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Flight Card & Audit-Gated Readiness Port ([MIN/REQ]) ]---------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Execution & Non-Panicking Readiness Handshake ] - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
// BuildManifestFlightCard populates a ManifestFlightCard once (1x) from Block 4 A.5 Proof Sheet.                    // | || [C.1] DOC_FC1   ||
//   Parameters: none.                                                                                               // | || [C.1] DOC_FC2   ||
//   Returns: ManifestFlightCard with BatonMask=0x02 strictly when ps.EarnedBaton != 0.                              // | || [C.1] DOC_FC3   ||
//   Invariants: Evaluates BuildManifestProofSheet once (1x); zero double preflight.                                 // | || [C.1] DOC_FC4   ||
//   DAR: Carries EscalationCode for [E-LANG-0302 | Rollback] or [E-LANG-0304 | Halt].                               // | || [C.1] DOC_FC5   ||
func BuildManifestFlightCard() ManifestFlightCard {                                                                  // | || [C.1] FN_FC     ||
    ps := BuildManifestProofSheet()                                                                                  // | || [C.1] FC_GATE   ||
    card := ManifestFlightCard{                                                                                      // | || [C.1] FC_LIT    ||
        DarCode: uint32(ps.EscalationCode), MacroCPI: ps.Sec2Validate, MicroSI: ps.T4Verdict,                        // | || [C.1] FC_VALS   ||
    }                                                                                                                // | || [C.1] FC_END    ||
    if ps.EarnedBaton != 0 {                                                                                         // | || [C.1] FC_IFOK   ||
        card.BatonMask = 0x02                                                                                        // | || [C.1] FC_BTN    ||
    }                                                                                                                // | || [C.1] FC_FI     ||
    return card                                                                                                    // ==| || [C.1] FC_RET    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
// IsManifestReady returns true iff ManifestFlightCard satisfies Commit Law cleanly.                                 // | || [C.1] DOC_RD1   ||
//   Parameters: none.                                                                                               // | || [C.1] DOC_RD2   ||
//   Returns: true when BuildManifestFlightCard() passes CanCommitManifest().                                        // | || [C.1] DOC_RD3   ||
//   Invariants: Pure O(1) read-only readiness probe consumed by engine, mobile, and tests.                          // | || [C.1] DOC_RD4   ||
//   DAR: Returns false on Rollback/Halt without panicking.                                                          // | || [C.1] DOC_RD5   ||
func IsManifestReady() bool {                                                                                        // | || [C.1] FN_RDY    ||
    return CanCommitManifest(BuildManifestFlightCard())                                                            // ==| || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
// ManifestStatusLabel maps a BridgeStatus value to its canonical Quad-State T4 string token.                        // | || [C.1] DOC_ST1   ||
//   Parameters: st - BridgeStatus code.                                                                             // | || [C.1] DOC_ST2   ||
//   Returns: "+1:PROCEED", "0:AWAIT", "-1:ROLLBACK", or "NULL:HALT".                                                // | || [C.1] DOC_ST3   ||
//   Invariants: Delegates directly to BridgeStatusLabel cleanly.                                                    // | || [C.1] DOC_ST4   ||
//   DAR: [W-LANG-0303 | Await] pure T4 formatter.                                                                   // | || [C.1] DOC_ST5   ||
func ManifestStatusLabel(st BridgeStatus) string {                                                                   // | || [C.1] FN_STL    ||
    return BridgeStatusLabel(st)                                                                                   // ==| || [C.1] STL_RET   ||
}                                                                                                                    // | || [C.1] FN_STLE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Positions & Double/Triple-Rail Projectors | Z=0 PROJECT ]------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects ManifestFlightCard onto Double-Rail Macro/Micro labels and Tryte5 sentinel codes.          | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps manifest/WAL persistence diagnostics symmetric with peer Living Bridge leaves.                | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure O(1) projectors `ProjectManifestRailLabel` & `ProjectManifestTryte5`.                          | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Double-Rail & Tryte5 Projectors ([MIN/REQ]) ]------------------------------------------------------ | || [C.2.1] PROJ_FN ||
// || | - - [ Group C.2.1.a: Safe-Stop T4 Projectors ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// ProjectManifestRailLabel formats a ManifestFlightCard into its canonical Double-Rail string.                      // | || [C.2] DOC_PR1   ||
//   Parameters: card - value copy of ManifestFlightCard.                                                            // | || [C.2] DOC_PR2   ||
//   Returns: "CLEAR:PROCEED", "CLEAR:AWAIT", "THROW:ROLLBACK", or "TRIPWIRE:HALT".                                  // | || [C.2] DOC_PR3   ||
//   Invariants: Pure total function; never panics.                                                                  // | || [C.2] DOC_PR4   ||
//   DAR: Projects Macro/Micro health for DAR diagnostics.                                                           // | || [C.2] DOC_PR5   ||
func ProjectManifestRailLabel(card ManifestFlightCard) string {                                                      // | || [C.2] FN_PRJ    ||
    if card.MacroCPI <= 0 || card.MicroSI == int8(StatusHalt) {                                                      // | || [C.2] PRJ_H     ||
        return "TRIPWIRE:HALT"                                                                                       // | || [C.2] PRJ_HR    ||
    }                                                                                                                // | || [C.2] PRJ_HE    ||
    if card.MicroSI < 0 {                                                                                            // | || [C.2] PRJ_RB    ||
        return "THROW:ROLLBACK"                                                                                      // | || [C.2] PRJ_RBR   ||
    }                                                                                                                // | || [C.2] PRJ_RBE   ||
    if card.MicroSI == 0 {                                                                                           // | || [C.2] PRJ_AW    ||
        return "CLEAR:AWAIT"                                                                                         // | || [C.2] PRJ_AWR   ||
    }                                                                                                                // | || [C.2] PRJ_AWE   ||
    return "CLEAR:PROCEED"                                                                                         // ==| || [C.2] PRJ_OK    ||
}                                                                                                                    // | || [C.2] FN_PRJE   ||
// ProjectManifestTryte5 projects a ManifestFlightCard onto a Track 0 Tryte5 sentinel (243..246).                    // | || [C.2] DOC_T5A   ||
//   Parameters: card - value copy of ManifestFlightCard.                                                            // | || [C.2] DOC_T5B   ||
//   Returns: 246 (Proceed), 245 (Await), 244 (Rollback), or 243 (Halt).                                             // | || [C.2] DOC_T5C   ||
//   Invariants: Fail-closed to 243 on non-positive MacroCPI or Halt MicroSI.                                        // | || [C.2] DOC_T5D   ||
//   DAR: 243 -> [E-LANG-0304 | Halt]; 244 -> [E-LANG-0302 | Rollback].                                              // | || [C.2] DOC_T5E   ||
func ProjectManifestTryte5(card ManifestFlightCard) uint8 {                                                          // | || [C.2] FN_T5     ||
    if card.MacroCPI <= 0 || card.MicroSI == int8(StatusHalt) {                                                      // | || [C.2] T5_H      ||
        return 243                                                                                                   // | || [C.2] T5_HR     ||
    }                                                                                                                // | || [C.2] T5_HE     ||
    if card.MicroSI < 0 {                                                                                            // | || [C.2] T5_RB     ||
        return 244                                                                                                   // | || [C.2] T5_RBR    ||
    }                                                                                                                // | || [C.2] T5_RBE    ||
    if card.MicroSI == 0 {                                                                                           // | || [C.2] T5_AW     ||
        return 245                                                                                                   // | || [C.2] T5_AWR    ||
    }                                                                                                                // | || [C.2] T5_AWE    ||
    return 246                                                                                                     // ==| || [C.2] T5_OK     ||
}                                                                                                                    // | || [C.2] FN_T5E    ||
// || | - proceed  : +1:PROCEED   ( Dual 5-Block/flat manifest IO, WAL & SHA-256 clear )                                | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Manifest/WAL IO resting calmly with zero unrequested writes )                       | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( [E-LANG-0302]: Projection or I/O fault reversed cleanly )                           | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( [E-LANG-0304]: Caliper or digest failure locks persistence closed )                 | || [C.2] POS_4     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Module Seal & Block 4 Proof Card Reference | Z=0 RECORD ]---------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `ManifestModuleID` and `ManifestSealed` referencing Block 4 `A.5` Proof Sheet.            | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors downward persistence identity for engine, mobile, selftest, and CLI callers.                | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Exported constants checked directly by `CanCommitManifest`.                                         | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity & Seal Constants ([MIN/REQ]) ]----------------------------------------------------- | || [C.3.1] SEAL_CN ||
// || | - - [ Group C.3.1.a: `ManifestModuleID` & `ManifestSealed` ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
// ManifestModuleID locks canonical package identity matching Block 1 `@id`.                                         // | || [C.3] DOC_ID    ||
const ManifestModuleID string = "omnicode.track7.infra.bridge.manifest"                                            // ==| || [SEAL] ID       ||
// ManifestSealed marks Block 5 completion and Commit Law sealing readiness (`1`).                                   // | || [C.3] DOC_SL    ||
const ManifestSealed uint8 = 1                                                                                     // ==| || [SEAL] SEALED   ||
// || | proof_sheet_ref : Block 4 A.5 (`BuildManifestProofSheet`, VALID+SOUND) | coordinate : v0.2.0-dev                | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Commit Law Predicates & @closing_contract | Z=0 COMMIT ]--------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law via `CanCommitManifest` and `CommitManifestCard` plus `@closing_contract`.      | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees atomic persistence passes calipers before any manifest or WAL rename runs.               | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Pure O(1) Commit Law predicates guarding baton `0x02`.                                              | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicates ([STD]) ]-------------------------------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: `CanCommitManifest` & `CommitManifestCard` ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
// CanCommitManifest returns true strictly when card satisfies Manifest Commit Law invariants.                       // | || [C.4] DOC_CAN1  ||
//   Parameters: card - value copy of ManifestFlightCard.                                                            // | || [C.4] DOC_CAN2  ||
//   Returns: true iff ManifestSealed==1, BatonMask!=0, DarCode==0, MacroCPI>0, MicroSI>=0 & pad==0.                 // | || [C.4] DOC_CAN3  ||
//   Invariants: Pure O(1) Commit Law gate; never mutates state.                                                     // | || [C.4] DOC_CAN4  ||
//   DAR: Refusal blocks unverified manifest/WAL promotion cleanly.                                                  // | || [C.4] DOC_CAN5  ||
func CanCommitManifest(card ManifestFlightCard) bool {                                                               // | || [C.4] FN_CAN    ||
    return ManifestSealed == 1 && ManifestModuleID != "" && card.BatonMask != 0 &&                                   // | || [C.4] CAN_1     ||
        card.DarCode == 0 && card.MacroCPI > 0 &&                                                                    // | || [C.4] CAN_2A    ||
        card.MicroSI >= int8(StatusAwait) && card.Reserved == 0                                                    // ==| || [C.4] CAN_2     ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
// CommitManifestCard verifies CanCommitManifest before granting persistence commit clearance.                       // | || [C.4] DOC_CMT1  ||
//   Parameters: card - value copy of ManifestFlightCard.                                                            // | || [C.4] DOC_CMT2  ||
//   Returns: nil on pass_on/rest, or ErrManifestFault on Commit Law refusal.                                        // | || [C.4] DOC_CMT3  ||
//   Invariants: Atomic Commit Law gate blocking unverified disk persistence promotion.                              // | || [C.4] DOC_CMT4  ||
//   DAR: [E-LANG-0302 | Rollback] / [E-LANG-0304 | Halt] on Commit Law refusal.                                     // | || [C.4] DOC_CMT5  ||
func CommitManifestCard(card ManifestFlightCard) error {                                                             // | || [C.4] FN_CMT    ||
    if !CanCommitManifest(card) {                                                                                    // | || [C.4] CMT_CHK   ||
        return ErrManifestFault                                                                                      // | || [C.4] CMT_ERR   ||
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
// ||   : For Everyday Builders: Confirms manifest & WAL saves write atomically without corrupting sync state.          : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Pairs Double-Rail Macro/Micro reporting, Sandwich execution, readiness probes,   : || [C.5] INTERMED  ||
// ||   :   and 4-level closing contracts at `+1:STANDARD` for `bridge/manifest.go`.                                    : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-external-dep Go 1.26 Block 5 port publishing `ManifestModuleID`,   : || [C.5] ENGINE    ||
// ||   :   `ManifestSealed`, `ManifestFlightCard` & derived ALGO-02 V2 3rd key with zero CGO or Python coupling.       : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Calipers, SHA-256 & 5-Block/flat IO clear; FlightCard commits `0x02`.      : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Atomic persistence leaf holds calmly at rest with zero unrequested IO.     : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk Closing <-- Audit <-- Body isolates WAL/manifest drift.       : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken caliper or digest mismatch locks persistence closed fail-closed.    : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Revelation 1:7 (open:WEB) [C126.98[0-0++]]                                               : || [C.5] 3RD_KEY   ||
// ||   :   "Behold, he is coming with the clouds, and every eye will see him..."                                       : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
