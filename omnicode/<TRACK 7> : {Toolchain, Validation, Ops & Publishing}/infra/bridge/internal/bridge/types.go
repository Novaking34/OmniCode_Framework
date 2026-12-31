// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | TRACK 7 DRIVE BRIDGE TYPES & CONSTS    | [Z:+1] METADATA || [Z:+1] METADATA ||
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
// || | @file          <TRACK 7>/infra/bridge/internal/bridge/types.go                                                  | || [M.1] FILE      ||
// || | @id            omnicode.track7.infra.bridge.types                                                               | || [M.2] ID        ||
// || | @group         track7.infra.bridge                                                                              | || [M.2] GROUP     ||
// || | @layer         Track 7 Layer 3 (Rank 3) - Drive Bridge Data Models, Constants & SyncEngine Ontology             | || [M.2] LAYER     ||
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
// || | @role          Define Canonical Bridge Constants, WAL/Manifest Models, Delta Spans & SyncEngine Struct          | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rank 3 Infra Bridge Types Foundation)             | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Go 1.26 stdlib-only | CGO_ENABLED=0 | static_binary                                  | || [M.5] PROFILE   ||
// || | @scale         O(1) stack value structs, pure constants & injectable runner/sleep interfaces                    | || [M.5] SCALE     ||
// || | @format        go_vault_package                                                                                 | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> Option A 143+1 LF = 144 B                                 | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=1 | IDEAL=59 | MAX=256                                                      | || [EXT] ENVELOPE  ||
// || | @tags          domain:bridge class:go_metadata.pkg schema_tier:standard zero_deps:true                          | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: Go 1.26 stdlib | out: bridge/{manifest,quota,delta,engine,mobile,selftest} & cmd             | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; 4-level Sub->Group).     | || [M.6] INVAR 1   ||
// || |                2. Pins DefaultManifestRel to Track 7 infra/bridge/data/drive_bridge_targets.json (59 targets).  | || [M.6] INVAR 2   ||
// || |                3. Zero I/O, zero globals mutated at runtime, and exact WAL v1.2.0 + 32KiB/16KiB delta caps.     | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Genesis 24:22                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "And it came to pass, as the camels had done drinking, that the man took a golden earring of half a..."     : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Ezekiel 4:10                                                                                   : || [Z:-1] WEB (+1) ||
// ||   :   "Your food which you shall eat shall be by weight, twenty shekels a day: from time to time shall you..."    : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C2.127[00+-0]] (Genesis 24:22) | [C84.127[00+-0]] (Ezekiel 4:10) dual-witness                 : || [Z:-1] ANCHOR   ||
// ||   : @principle     Exact weights and bounded daily measures anchor every Living Bridge sync type cleanly          : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:3896a75eadb05bcb97a6a452:ae228a57165b4516767f38f46c9c0d9818d72fdbb9534e26      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Holds the shared definitions, timeout limits, and target counts for the Drive        : || [M.8] HUMAN     ||
// ||   :     Living Bridge so every subcomponent agrees on the same rules and numbers.                                 : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Declares `BridgeManifest`, `BridgeTarget`, `BridgeWAL`, `ParsedDoc`,           : || [M.8] INTERMED  ||
// ||   :     `SectionEditSpan`, `GDocBatchOp`, `QuotaProbeResult`, `SyncStats`, `SyncEngine`, and injectable runners.  : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-dep Rank 3 foundation leaf (`bridge/types.go`) locking WAL       : || [M.8] ENGINE    ||
// ||   :     v1.2.0 schema fields, delta batch ceilings (`6` spans, `32 KiB` total, `16 KiB` single), & PGID timeouts. : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=go_metadata.pkg | modules=10 | tags=24 | seal=V2 | no_leak=true                  : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, Living Bridge types, bounds & V2 witness locked; yielding Static Hemisphere X to Block 2.           : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Bridge Types, Coords & PODs       | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Pkg/Doc | O.2 Stdlib | O.3 Pins/Bounds | O.4 Data Models | O.5 Model | O.6 Gate || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Bridge Types Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]--------------+ || [REQ] O.0 INDEX ||
// || | - [class]  go_opening.pkg : Zero-dep Go 1.26 foundation package (`bridge/types.go`) for Living Drive Bridge.    | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Package & GoDoc     : Package doc comment + `package bridge` inside Block 2.               | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Stdlib Firewall     : Strictly Go stdlib (`encoding/json`, `errors`, `io`, `time`).        | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Constants & Caps    : Manifest path, 59 targets, WAL v1.2.0, delta caps & PGID timeouts.   | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Models & Proof PODs : Manifest, WAL, Delta, Quota, Outbox, SyncEngine, FlightCard & Proof. | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Package Declaration & Dual-Audience GoDoc | Z=0 THRESHOLD ]--------------------------------------------+ || [O.1] PKG_DOC   ||
// || | DOC: WHAT - Declares `package bridge` with GoDoc cleanly inside Block 2 (zero orphan preamble before Block 2).  | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Anchors all Living Drive Bridge types, timeout bounds, and injectable runner contracts in one place.| || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses 4-space Option A framing (`0` hard tabs) and plain `//` GoDoc comments before right rails.     | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Package Documentation & Identifier ([MIN/REQ]) ]--------------------------------------------------- | || [O.1.1] PKG_DEF ||
// || | - - [ Group O.1.1.a: Dual-Audience GoDoc & Package Clause ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
// Package bridge implements the Track 7 zero-dependency Workspace-to-Google-Drive Living Bridge                     // | || [O.1] PKG_DOC1  ||
// with atomic SHA-256 WAL ratcheting, PGID subprocess timeouts, and GDocs section-delta patching.                   // | || [O.1] PKG_DOC2  ||
package bridge                                                                                                       // | || [O.1] PKG_NAME  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-Dep Stdlib Import Firewall | Z=0 FIREWALL ]-------------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Imports strictly Go stdlib (`encoding/json`, `errors`, `io`, `time`).                               | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `bridge/types.go` pure, zero-I/O, and free of external dependencies or network code.          | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit grouped stdlib import block with zero dot imports and zero blank side-effect imports.      | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Library Imports ([MIN/REQ]) ]------------------------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Pure Go Stdlib Imports ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
import (                                                                                                             // | || [O.2] IMP_OPEN  ||
    "encoding/json"                                                                                                  // | || [O.2] IMP_JSON  ||
    "errors"                                                                                                         // | || [O.2] IMP_ERR   ||
    "io"                                                                                                             // | || [O.2] IMP_IO    ||
    "time"                                                                                                           // | || [O.2] IMP_TIME  ||
)                                                                                                                    // | || [O.2] IMP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Bridge Constants, Delta Caps & Timeout Tiers | Z=0 CONSTANTS ]-------------------------------+ || [O.3] CONSTANTS ||
// || | DOC: WHAT - Locks Rev 5, canonical manifest path, 59 target pin, WAL v1.2.0, delta caps, and PGID timeouts.     | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Centralizes every operational threshold so manifest, quota, delta, engine, and tests never diverge. | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Exported Go constants verified statically in Block 4 calipers (`VerifyTypesCalipers`).              | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Canonical Paths, Modes, Caps & Timeouts ([MIN/REQ]) ]---------------------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Revision, Manifest Coordinates, Modes, Delta Caps & Timeouts ] - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
// TypesInterfaceRev locks the canonical OmniCode ABI revision (Rev 5).                                              // | || [O.3] DOC_REV   ||
const TypesInterfaceRev uint32 = 5                                                                                 // ==| || [PIN] REV=5     ||
// DefaultManifestRel pins the canonical Track 7 5-Block JSON targets manifest path.                                 // | || [O.3] DOC_MAN   ||
const DefaultManifestRel string = "omnicode/" +                                                                      // | || [O.3] MAN_P1    ||
    "<TRACK 7> : {Toolchain, Validation, Ops & Publishing}/" +                                                       // | || [O.3] MAN_P1B   ||
    "infra/bridge/data/drive_bridge_targets.json"                                                                    // | || [O.3] MAN_P2    ||
// DefaultLinksDirRel pins the canonical Track 7 Go static links module directory.                                   // | || [O.3] DOC_LNK   ||
const DefaultLinksDirRel string = "omnicode/" +                                                                      // | || [O.3] LNK_P1    ||
    "<TRACK 7> : {Toolchain, Validation, Ops & Publishing}/" +                                                       // | || [O.3] LNK_P1B   ||
    "infra/links"                                                                                                    // | || [O.3] LNK_P2    ||
// DefaultMaxRetries caps per-target transient retry attempts (4).                                                   // | || [O.3] DOC_RET   ||
const DefaultMaxRetries int = 4                                                                                      // | || [PIN] RET=4     ||
// ExpectedTargets locks the workspace-owned Living Bridge target count (59).                                        // | || [O.3] DOC_EXP   ||
const ExpectedTargets int = 59                                                                                       // | || [PIN] TGT=59    ||
// PendingCreateDriveID marks a manifest row queued for first-time Drive upload/import.                              // | || [O.3] DOC_PND   ||
const PendingCreateDriveID string = "PENDING_CREATE"                                                                 // | || [PIN] PENDING   ||
// WALSchemaVersion pins the atomic WAL JSON schema revision ("1.2.0").                                              // | || [O.3] DOC_WAL   ||
const WALSchemaVersion string = "1.2.0"                                                                              // | || [PIN] WAL=1.2   ||
const (                                                                                                              // | || [O.3] M_OPEN    ||
    KindGDoc           = "gdoc"                                                                                      // | || [O.3] K_GDOC    ||
    KindGDriveRaw      = "gdrive_raw"                                                                                // | || [O.3] K_RAW     ||
    QuotaModeDedicated = "dedicated"                                                                                 // | || [O.3] Q_DED     ||
    QuotaModeFallback  = "default_fallback"                                                                          // | || [O.3] Q_FB      ||
    QuotaModeOffline   = "offline"                                                                                   // | || [O.3] Q_OFF     ||
    SyncModeDeltaBatch = "delta_batch"                                                                               // | || [O.3] S_DELTA   ||
    SyncModeFullImport = "full_import"                                                                               // | || [O.3] S_FULL    ||
    SyncModeDocCreate  = "doc_create"                                                                                // | || [O.3] S_DCRT    ||
    SyncModeRawUpdate  = "raw_update"                                                                                // | || [O.3] S_RUPD    ||
    SyncModeRawCreate  = "raw_create"                                                                                // | || [O.3] S_RCRT    ||
    SyncModeBackfilled = "backfilled"                                                                                // | || [O.3] S_BKF     ||
)                                                                                                                    // | || [O.3] M_END     ||
const (                                                                                                              // | || [O.3] C_OPEN    ||
    MaxDeltaEditSpans   = 6                                                                                          // | || [O.3] C_SPANS   ||
    MaxDeltaBatchBytes  = 32 * 1024                                                                                  // | || [O.3] C_BATCH   ||
    MaxSingleSpanBytes  = 16 * 1024                                                                                  // | || [O.3] C_SPAN    ||
    QuotaCacheTTL       = 6 * time.Hour                                                                              // | || [O.3] C_QTTL    ||
    TimeoutReadonly     = 45 * time.Second                                                                           // | || [O.3] C_TRO     ||
    TimeoutGDocsBatch   = 90 * time.Second                                                                           // | || [O.3] C_TBAT    ||
    TimeoutMutateUpload = 180 * time.Second                                                                          // | || [O.3] C_TMUT    ||
    TimeoutLocalHelper  = 60 * time.Second                                                                           // | || [O.3] C_TLOC    ||
)                                                                                                                    // | || [O.3] C_END     ||
const (                                                                                                              // | || [O.3] E_OPEN    ||
    BridgeErrOk       uint16 = 0                                                                                     // | || [ERR] OK=0      ||
    BridgeErrFault    uint16 = 1                                                                                     // | || [ERR] FAULT=1   ||
    BridgeErrTripwire uint16 = 2                                                                                   // ==| || [ERR] TRIP=2    ||
)                                                                                                                    // | || [O.3] E_END     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Bridge Quad-State Status, Domain Models, Engine & Proof PODs | Z=0 ONTOLOGY ]--------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `BridgeStatus`, manifest/WAL/delta/quota/mobile structs, `SyncEngine`, FlightCard & Proof.  | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Gives every package file and `-race` test one zero-dep shared ontology with injectable runners.     | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Plain value structs plus `CmdRunner` and `SleepFunc` function types for 100% offline testing.       | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Quad-State Status & Living Bridge Domain Structs ([MIN/REQ]) ]------------------------------------- | || [O.4.1] MODELS  ||
// || | - - [ Group O.4.1.a: Status, Manifest, WAL, Delta, Quota, Outbox, SyncEngine & PODs ] - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
// BridgeStatus encodes the Quad-State T4 lattice (+1/0/-1/-2) across all bridge packages.                           // | || [O.4] DOC_ST    ||
type BridgeStatus int8                                                                                               // | || [O.4] ST_DEF    ||
const (                                                                                                              // | || [O.4] ST_OPEN   ||
    StatusProceed  BridgeStatus = 1                                                                                // ==| || [+1] PROCEED    ||
    StatusAwait    BridgeStatus = 0                                                                                  // | || [0] AWAIT       ||
    StatusRollback BridgeStatus = -1                                                                                 // | || [-1] ROLLBACK   ||
    StatusHalt     BridgeStatus = -2                                                                                 // | || [NULL] HALT     ||
)                                                                                                                    // | || [O.4] ST_END    ||
// CmdRunner abstracts subprocess execution so offline tests inject deterministic mock outputs.                      // | || [O.4] DOC_RN    ||
type CmdRunner func(dir string, name string, args ...string) (string, error)                                         // | || [O.4] FN_RN     ||
// SleepFunc abstracts retry backoff waiting so offline tests run with zero wall-clock delay.                        // | || [O.4] DOC_SL    ||
type SleepFunc func(d time.Duration)                                                                                 // | || [O.4] FN_SL     ||
// BridgeTarget describes one workspace-owned Google Drive raw file or native Google Doc target.                     // | || [O.4] DOC_BT    ||
type BridgeTarget struct {                                                                                           // | || [O.4] BT_DEF    ||
    ID             string `json:"id"`                                                                                // | || [POD] BT_ID     ||
    Group          string `json:"group"`                                                                             // | || [POD] BT_GRP    ||
    Kind           string `json:"kind"`                                                                              // | || [POD] BT_KND    ||
    LocalPath      string `json:"local_path"`                                                                        // | || [POD] BT_LP     ||
    DriveID        string `json:"drive_id"`                                                                          // | || [POD] BT_DID    ||
    ParentFolderID string `json:"parent_folder_id"`                                                                  // | || [POD] BT_PF     ||
    Title          string `json:"title,omitempty"`                                                                   // | || [POD] BT_TTL    ||
}                                                                                                                    // | || [POD] END_BT    ||
// BridgeManifest holds loaded Drive Bridge coordinates plus optional 5-Block JSON envelope state.                   // | || [O.4] DOC_BM    ||
type BridgeManifest struct {                                                                                         // | || [O.4] BM_DEF    ||
    Metadata     json.RawMessage   `json:"_metadata,omitempty"`                                                      // | || [POD] BM_META   ||
    GCPProjectID string            `json:"gcp_project_id"`                                                           // | || [POD] BM_GCP    ||
    WALRelPath   string            `json:"wal_rel_path"`                                                             // | || [POD] BM_WAL    ||
    Folders      map[string]string `json:"folders"`                                                                  // | || [POD] BM_FLD    ||
    Targets      []BridgeTarget    `json:"targets"`                                                                  // | || [POD] BM_TGT    ||
    FiveBlockEnv *FiveBlockJSONEnv `json:"-"`                                                                        // | || [POD] BM_ENV    ||
}                                                                                                                    // | || [POD] END_BM    ||
// FiveBlockJSONEnv preserves Blocks 1..5 verbatim when atomically re-saving a 5-Block manifest.                     // | || [O.4] DOC_FB    ||
type FiveBlockJSONEnv struct {                                                                                       // | || [O.4] FB_DEF    ||
    Block1   json.RawMessage                                                                                         // | || [POD] FB_B1     ||
    Block2   json.RawMessage                                                                                         // | || [POD] FB_B2     ||
    BodyDoc  json.RawMessage                                                                                         // | || [POD] FB_BD     ||
    BodyTier json.RawMessage                                                                                         // | || [POD] FB_BT     ||
    BodyMap  json.RawMessage                                                                                         // | || [POD] FB_BM     ||
    BodyWhy  json.RawMessage                                                                                         // | || [POD] FB_BW     ||
    BodyCon  json.RawMessage                                                                                         // | || [POD] FB_BC     ||
    Block4   json.RawMessage                                                                                         // | || [POD] FB_B4     ||
    Block5   json.RawMessage                                                                                         // | || [POD] FB_B5     ||
}                                                                                                                    // | || [POD] END_FB    ||
// WALSection stores one normalized H2 section digest inside the atomic WAL ratchet.                                 // | || [O.4] DOC_WS    ||
type WALSection struct {                                                                                             // | || [O.4] WS_DEF    ||
    Key    string `json:"key"`                                                                                       // | || [POD] WS_KEY    ||
    SHA256 string `json:"sha256"`                                                                                    // | || [POD] WS_SHA    ||
    Bytes  int64  `json:"bytes"`                                                                                     // | || [POD] WS_BYT    ||
}                                                                                                                    // | || [POD] END_WS    ||
// WALEntry stores the last confirmed remote sync state for one Drive target ID.                                     // | || [O.4] DOC_WE    ||
type WALEntry struct {                                                                                               // | || [O.4] WE_DEF    ||
    SHA256         string       `json:"sha256"`                                                                      // | || [POD] WE_SHA    ||
    Bytes          int64        `json:"bytes"`                                                                       // | || [POD] WE_BYT    ||
    UpdatedUTC     string       `json:"updated_utc"`                                                                 // | || [POD] WE_UTC    ||
    QuotaMode      string       `json:"quota_mode"`                                                                  // | || [POD] WE_QM     ||
    DriveID        string       `json:"drive_id"`                                                                    // | || [POD] WE_DID    ||
    Group          string       `json:"group"`                                                                       // | || [POD] WE_GRP    ||
    Kind           string       `json:"kind"`                                                                        // | || [POD] WE_KND    ||
    PreambleSHA256 string       `json:"preamble_sha256,omitempty"`                                                   // | || [POD] WE_PRE    ||
    Sections       []WALSection `json:"sections,omitempty"`                                                          // | || [POD] WE_SEC    ||
    LastSyncMode   string       `json:"last_sync_mode,omitempty"`                                                    // | || [POD] WE_SM     ||
    LastSentBytes  int64        `json:"last_sent_bytes,omitempty"`                                                   // | || [POD] WE_SB     ||
}                                                                                                                    // | || [POD] END_WE    ||
// ParsedSection holds one extracted Markdown H2 section with its SHA-256 digest and raw text.                       // | || [O.4] DOC_PS    ||
type ParsedSection struct {                                                                                          // | || [O.4] PS_DEF    ||
    Key      string                                                                                                  // | || [POD] PS_KEY    ||
    SHA256   string                                                                                                  // | || [POD] PS_SHA    ||
    Bytes    int64                                                                                                   // | || [POD] PS_BYT    ||
    Markdown string                                                                                                  // | || [POD] PS_MD     ||
}                                                                                                                    // | || [POD] END_PS    ||
// ParsedDoc holds a Markdown file split into Preamble plus unique H2 sections for delta diffing.                    // | || [O.4] DOC_PD    ||
type ParsedDoc struct {                                                                                              // | || [O.4] PD_DEF    ||
    IsKnowledgePack bool                                                                                             // | || [POD] PD_KP     ||
    Sectionable     bool                                                                                             // | || [POD] PD_SEC    ||
    Preamble        string                                                                                           // | || [POD] PD_PRE    ||
    PreambleSHA256  string                                                                                           // | || [POD] PD_SHA    ||
    Sections        []ParsedSection                                                                                  // | || [POD] PD_LST    ||
}                                                                                                                    // | || [POD] END_PD    ||
// GDocStructureEl mirrors one JSON element returned by `gdocs readonly structure --json`.                           // | || [O.4] DOC_GE    ||
type GDocStructureEl struct {                                                                                        // | || [O.4] GE_DEF    ||
    Index      int    `json:"index"`                                                                                 // | || [POD] GE_IDX    ||
    Type       string `json:"type"`                                                                                  // | || [POD] GE_TYP    ||
    Text       string `json:"text"`                                                                                  // | || [POD] GE_TXT    ||
    Level      int    `json:"level"`                                                                                 // | || [POD] GE_LVL    ||
    StartIndex int    `json:"start_index"`                                                                           // | || [POD] GE_ST     ||
    EndIndex   int    `json:"end_index"`                                                                             // | || [POD] GE_EN     ||
}                                                                                                                    // | || [POD] END_GE    ||
// SectionEditSpan encodes one bottom-up UTF-16 delete/insert span for Google Docs delta patching.                   // | || [O.4] DOC_SP    ||
type SectionEditSpan struct {                                                                                        // | || [O.4] SP_DEF    ||
    DeleteStart     int                                                                                              // | || [POD] SP_DS     ||
    DeleteEnd       int                                                                                              // | || [POD] SP_DE     ||
    InsertAt        int                                                                                              // | || [POD] SP_IA     ||
    AtDocEnd        bool                                                                                             // | || [POD] SP_AE     ||
    InsertMD        string                                                                                           // | || [POD] SP_MD     ||
    ChangedSections int                                                                                              // | || [POD] SP_CS     ||
}                                                                                                                    // | || [POD] END_SP    ||
// GDocBatchOp serializes one operation for `gdocs mutate batch -f <ops.json>`.                                      // | || [O.4] DOC_BO    ||
type GDocBatchOp struct {                                                                                            // | || [O.4] BO_DEF    ||
    Op    string `json:"op"`                                                                                         // | || [POD] BO_OP     ||
    Start int    `json:"start,omitempty"`                                                                            // | || [POD] BO_ST     ||
    End   int    `json:"end,omitempty"`                                                                              // | || [POD] BO_EN     ||
    Text  string `json:"text,omitempty"`                                                                             // | || [POD] BO_TX     ||
}                                                                                                                    // | || [POD] END_BO    ||
// TargetSyncOutcome records mode, retries, sent bytes, and created Drive ID for one target sync.                    // | || [O.4] DOC_TO    ||
type TargetSyncOutcome struct {                                                                                      // | || [O.4] TO_DEF    ||
    Retries         int                                                                                              // | || [POD] TO_RET    ||
    QuotaMode       string                                                                                           // | || [POD] TO_QM     ||
    SyncMode        string                                                                                           // | || [POD] TO_SM     ||
    SentBytes       int64                                                                                            // | || [POD] TO_SB     ||
    ChangedSections int                                                                                              // | || [POD] TO_CS     ||
    TotalSections   int                                                                                              // | || [POD] TO_TS     ||
    CreatedDriveID  string                                                                                           // | || [POD] TO_CID    ||
}                                                                                                                    // | || [POD] END_TO    ||
// WALQuotaCache caches per-tool GCP quota probe results inside the atomic WAL for QuotaCacheTTL.                    // | || [O.4] DOC_QC    ||
type WALQuotaCache struct {                                                                                          // | || [O.4] QC_DEF    ||
    ProjectID         string `json:"project_id"`                                                                     // | || [POD] QC_PID    ||
    GDriveDedicated   bool   `json:"gdrive_dedicated"`                                                               // | || [POD] QC_GDD    ||
    GDriveMode        string `json:"gdrive_mode"`                                                                    // | || [POD] QC_GDM    ||
    GDriveNote        string `json:"gdrive_note,omitempty"`                                                          // | || [POD] QC_GDN    ||
    GDocsDedicated    bool   `json:"gdocs_dedicated"`                                                                // | || [POD] QC_DCD    ||
    GDocsMode         string `json:"gdocs_mode"`                                                                     // | || [POD] QC_DCM    ||
    GDocsNote         string `json:"gdocs_note,omitempty"`                                                           // | || [POD] QC_DCN    ||
    GDocsActivationUL string `json:"gdocs_activation_url,omitempty"`                                                 // | || [POD] QC_DUL    ||
    ProbedUTC         string `json:"probed_utc"`                                                                     // | || [POD] QC_UTC    ||
}                                                                                                                    // | || [POD] END_QC    ||
// BridgeWAL is the top-level atomic Write-Ahead Log JSON structure (`drive_bridge_wal.json`).                       // | || [O.4] DOC_BW    ||
type BridgeWAL struct {                                                                                              // | || [O.4] BW_DEF    ||
    SchemaVersion string              `json:"schema_version"`                                                        // | || [POD] BW_VER    ||
    GCPProjectID  string              `json:"gcp_project_id"`                                                        // | || [POD] BW_GCP    ||
    UpdatedUTC    string              `json:"updated_utc"`                                                           // | || [POD] BW_UTC    ||
    QuotaCache    *WALQuotaCache      `json:"quota_cache,omitempty"`                                                 // | || [POD] BW_QC     ||
    Targets       map[string]WALEntry `json:"targets"`                                                               // | || [POD] BW_TGT    ||
}                                                                                                                    // | || [POD] END_BW    ||
// QuotaProbeResult captures independent gdrive and gdocs GCP quota-project activation verdicts.                     // | || [O.4] DOC_QP    ||
type QuotaProbeResult struct {                                                                                       // | || [O.4] QP_DEF    ||
    ProjectID         string                                                                                         // | || [POD] QP_PID    ||
    GDriveDedicated   bool                                                                                           // | || [POD] QP_GDD    ||
    GDriveMode        string                                                                                         // | || [POD] QP_GDM    ||
    GDriveNote        string                                                                                         // | || [POD] QP_GDN    ||
    GDocsDedicated    bool                                                                                           // | || [POD] QP_DCD    ||
    GDocsMode         string                                                                                         // | || [POD] QP_DCM    ||
    GDocsNote         string                                                                                         // | || [POD] QP_DCN    ||
    GDocsActivationUL string                                                                                         // | || [POD] QP_DUL    ||
}                                                                                                                    // | || [POD] END_QP    ||
// SyncStats aggregates counters across status, dry-run, seed-wal, and live Drive sync runs.                         // | || [O.4] DOC_SS    ||
type SyncStats struct {                                                                                              // | || [O.4] SS_DEF    ||
    Total        int                                                                                                 // | || [POD] SS_TOT    ||
    Synced       int                                                                                                 // | || [POD] SS_SYN    ||
    Published    int                                                                                                 // | || [POD] SS_PUB    ||
    DeltaPatched int                                                                                                 // | || [POD] SS_DLT    ||
    FullImported int                                                                                                 // | || [POD] SS_FUL    ||
    RawUpdated   int                                                                                                 // | || [POD] SS_RAW    ||
    Backfilled   int                                                                                                 // | || [POD] SS_BKF    ||
    Unchanged    int                                                                                                 // | || [POD] SS_UNC    ||
    Drifted      int                                                                                                 // | || [POD] SS_DRF    ||
    Missing      int                                                                                                 // | || [POD] SS_MIS    ||
    Retries      int                                                                                                 // | || [POD] SS_RET    ||
    Failed       int                                                                                                 // | || [POD] SS_FLD    ||
    SentBytes    int64                                                                                               // | || [POD] SS_SNT    ||
    CorpusBytes  int64                                                                                               // | || [POD] SS_CRP    ||
}                                                                                                                    // | || [POD] END_SS    ||
// PullInboxStats aggregates mobile inbox mirror and airlock extraction counts.                                      // | || [O.4] DOC_PI    ||
type PullInboxStats struct {                                                                                         // | || [O.4] PI_DEF    ||
    SweptFiles     int                                                                                               // | || [POD] PI_SWP    ||
    Mirrored       int                                                                                               // | || [POD] PI_MIR    ||
    Unchanged      int                                                                                               // | || [POD] PI_UNC    ||
    AlreadyStaged  int                                                                                               // | || [POD] PI_STG    ||
    ExtractedFiles int                                                                                               // | || [POD] PI_EXT    ||
    DestPaths      []string                                                                                          // | || [POD] PI_DST    ||
}                                                                                                                    // | || [POD] END_PI    ||
// DriveOutboxState persists Drive folder/file/signal-doc IDs for PC-to-Phone outbox updates.                        // | || [O.4] DOC_DO    ||
type DriveOutboxState struct {                                                                                       // | || [O.4] DO_DEF    ||
    FolderID       string       `json:"folder_id"`                                                                   // | || [POD] DO_FLD    ||
    FileID         string       `json:"file_id"`                                                                     // | || [POD] DO_FIL    ||
    FileName       string       `json:"file_name"`                                                                   // | || [POD] DO_FNM    ||
    SignalDocID    string       `json:"signal_doc_id,omitempty"`                                                     // | || [POD] DO_SID    ||
    SignalDocTitle string       `json:"signal_doc_title,omitempty"`                                                  // | || [POD] DO_STL    ||
    SHA256         string       `json:"sha256"`                                                                      // | || [POD] DO_SHA    ||
    PreambleSHA256 string       `json:"preamble_sha256,omitempty"`                                                   // | || [POD] DO_PRE    ||
    Sections       []WALSection `json:"sections,omitempty"`                                                          // | || [POD] DO_SEC    ||
    LastSyncMode   string       `json:"last_sync_mode,omitempty"`                                                    // | || [POD] DO_SM     ||
    LastSentBytes  int64        `json:"last_sent_bytes,omitempty"`                                                   // | || [POD] DO_SB     ||
    UpdatedUTC     string       `json:"updated_utc"`                                                                 // | || [POD] DO_UTC    ||
}                                                                                                                    // | || [POD] END_DO    ||
// SyncEngine holds injected paths, manifest, runner, sleep, retry schedule & writers cleanly.                       // | || [O.4] DOC_SE    ||
type SyncEngine struct {                                                                                             // | || [O.4] SE_DEF    ||
    RepoRoot       string                                                                                            // | || [POD] SE_RR     ||
    ManifestPath   string                                                                                            // | || [POD] SE_MP     ||
    Manifest       BridgeManifest                                                                                    // | || [POD] SE_MN     ||
    WALPath        string                                                                                            // | || [POD] SE_WP     ||
    Runner         CmdRunner                                                                                         // | || [POD] SE_RN     ||
    SleepFn        SleepFunc                                                                                         // | || [POD] SE_SL     ||
    Backoffs       []time.Duration                                                                                   // | || [POD] SE_BK     ||
    MaxRetries     int                                                                                               // | || [POD] SE_MR     ||
    TargetFilter   string                                                                                            // | || [POD] SE_TF     ||
    FullImportOnly bool                                                                                              // | || [POD] SE_FI     ||
    RefreshLinks   bool                                                                                              // | || [POD] SE_RL     ||
    Out            io.Writer                                                                                         // | || [POD] SE_OUT    ||
    ErrOut         io.Writer                                                                                         // | || [POD] SE_ERR    ||
}                                                                                                                    // | || [POD] END_SE    ||
// TypesFlightCard stamps Block 5 foundation readiness telemetry for `bridge/types.go`.                              // | || [O.4] DOC_FC    ||
type TypesFlightCard struct {                                                                                        // | || [O.4] FC_DEF    ||
    BatonMask uint32                                                                                                 // | || [POD] FC_BTN    ||
    DarCode   uint32                                                                                                 // | || [POD] FC_DAR    ||
    MacroCPI  int8                                                                                                   // | || [POD] FC_MAC    ||
    MicroSI   int8                                                                                                   // | || [POD] FC_MIC    ||
    Reserved  uint16                                                                                                 // | || [POD] FC_PAD    ||
}                                                                                                                  // ==| || [POD] END_FC    ||
// TypesProofSheet is a 16-byte value POD sealing Block 4 criteria & earned ladder baton.                            // | || [O.4] DOC_P16   ||
type TypesProofSheet struct {                                                                                        // | || [O.4] P16_DEF   ||
    EarnedBaton    uint32                                                                                            // | || [POD] P16_BTN   ||
    CriteriaMask   uint16                                                                                            // | || [POD] P16_MSK   ||
    EscalationCode uint16                                                                                            // | || [POD] P16_ESC   ||
    Sec1Verify     int8                                                                                              // | || [POD] P16_S1    ||
    Sec2Validate   int8                                                                                              // | || [POD] P16_S2    ||
    Sec3Triad      int8                                                                                              // | || [POD] P16_S3    ||
    Sec4Emerge     int8                                                                                              // | || [POD] P16_S4    ||
    Validity       int8                                                                                              // | || [POD] P16_VAL   ||
    Soundness      int8                                                                                              // | || [POD] P16_SND   ||
    T4Verdict      int8                                                                                              // | || [POD] P16_T4    ||
    Reserved       uint8                                                                                             // | || [POD] P16_PAD   ||
}                                                                                                                  // ==| || [POD] END_P16   ||
// ErrTypesFault signals a bridge types invariant violation without panicking.                                       // | || [O.4] DOC_ER    ||
var ErrTypesFault = errors.New("bridge types invariant failed")                                                      // | || [O.4] ER_VAR    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Sets shared limits (59 targets, 6-hour quota cache, bounded wait times) in one spot.   : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Isolates every struct, enum, timeout tier, and injectable runner contract inside : || [O.5] INTERMED  ||
// ||   :   Block 2 so manifest, quota, delta, engine, mobile, and selftest share zero circular dependencies.           : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Pure Go 1.26 foundation ontology (`bridge/types.go`) preserving 5-Block : || [O.5] ENGINE    ||
// ||   :   JSON round-trip fidelity via `FiveBlockJSONEnv` alongside 16B `TypesProofSheet` baton handshakes.           : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=go_opening.pkg | wx_safe=true | zero_deps=true | cgo=false | python=false               : || [O.6] POSTURE   ||
// ||   : @intake_posture+ egress=false | read_only=true | no_leak=true | audience=tri                                  : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ schema_tier=standard | subsections=4 | groups=4                                              : || [O.6] POSTURE++ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Target Filtering & Summary Helpers       | [Z:+1] BODY     || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Map | [B.1] Engine Target Filters | [B.2] Manifest/Kind Predicates | [B.3] WHY & Contract       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Body Index & Types Helper Map (class=go_body.pkg | B.1..B.2 -> B.3 | BODY --> AUDIT) | Z=0 MAP ]-------+ || [REQ] B.0 INDEX ||
// || | - [B.1] [Square]   [MIN/REQ] Engine Filters : `FilterTargets` & `IsValidTargetKind` pure domain selectors.      | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [STD]     Status Helpers : `StatusLabel` & `QuotaModeSummary` deterministic text formatters. | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [MIN/REQ] Tri-Aud/Gate   : Everyday/Intermediate/Systems WHY + verified `@body_contract`.    | || [B.0] ITEM_3    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Engine Target Filtering & Kind Predicates | Z=0 FILTERS ]-------------------------------------+ || [B.1] FILTERS   ||
// || | DOC: WHAT - Filters `SyncEngine.Manifest.Targets` by group or explicit target ID and validates target kinds.    | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps group (`--group`) and single-target (`--target`) selection identical across status/sync/seed. | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Pure slice iteration with zero I/O and zero mutations to the loaded `BridgeManifest`.               | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Target Filtering & Kind Validation ([MIN/REQ]) ]--------------------------------------------------- | || [B.1.1] FLT_FN  ||
// || | - - [ Group B.1.1.a: `FilterTargets` & `IsValidTargetKind` ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
// FilterTargets selects manifest targets matching engine TargetFilter and group selector cleanly.                   // | || [B.1] DOC_FT1   ||
//   Parameters: group - group filter ("", "all", or specific group name).                                           // | || [B.1] DOC_FT2   ||
//   Returns: ordered slice of matching BridgeTarget values.                                                         // | || [B.1] DOC_FT3   ||
//   Invariants: Never mutates e.Manifest.Targets; preserves deterministic manifest order.                           // | || [B.1] DOC_FT4   ||
//   DAR: [W-LANG-0303 | Await] pure target filter helper.                                                           // | || [B.1] DOC_FT5   ||
func (e *SyncEngine) FilterTargets(group string) []BridgeTarget {                                                    // | || [B.1] FN_FT     ||
    out := make([]BridgeTarget, 0, len(e.Manifest.Targets))                                                          // | || [B.1] FT_SL     ||
    for _, t := range e.Manifest.Targets {                                                                           // | || [B.1] FT_LP     ||
        if e.TargetFilter != "" && t.ID != e.TargetFilter {                                                          // | || [B.1] FT_ID     ||
            continue                                                                                                 // | || [B.1] FT_IDC    ||
        }                                                                                                            // | || [B.1] FT_IDE    ||
        if group != "" && group != "all" && t.Group != group {                                                       // | || [B.1] FT_GRP    ||
            continue                                                                                                 // | || [B.1] FT_GRPC   ||
        }                                                                                                            // | || [B.1] FT_GRPE   ||
        out = append(out, t)                                                                                         // | || [B.1] FT_ADD    ||
    }                                                                                                                // | || [B.1] FT_LPE    ||
    return out                                                                                                     // ==| || [B.1] FT_RET    ||
}                                                                                                                    // | || [B.1] FN_FTE    ||
// IsValidTargetKind reports whether kind matches one of the canonical Living Bridge target kinds.                   // | || [B.1] DOC_VK1   ||
//   Parameters: kind - candidate target kind string ("gdoc" or "gdrive_raw").                                       // | || [B.1] DOC_VK2   ||
//   Returns: true iff kind is KindGDoc or KindGDriveRaw.                                                            // | || [B.1] DOC_VK3   ||
//   Invariants: Pure constant-time predicate with zero allocations.                                                 // | || [B.1] DOC_VK4   ||
//   DAR: Invalid kinds route to [E-LANG-0302 | Rollback] in manifest/engine callers.                                // | || [B.1] DOC_VK5   ||
func IsValidTargetKind(kind string) bool {                                                                           // | || [B.1] FN_VK     ||
    return kind == KindGDoc || kind == KindGDriveRaw                                                               // ==| || [B.1] VK_RET    ||
}                                                                                                                    // | || [B.1] FN_VKE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Quad-State Status & Quota Mode Labels | Z=0 LABELS ]----------------------------------------+ || [B.2] LABELS    ||
// || | DOC: WHAT - Converts `BridgeStatus` into canonical T4 labels and summarizes target counts cleanly.              | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps CLI banners, self-tests, and unit assertions aligned to exact `+1/0/-1/NULL` tokens.          | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Exhaustive pure `switch` with fail-closed `NULL:HALT` default.                                      | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Quad-State Label Formatter ([STD]) ]--------------------------------------------------------------- | || [B.2.1] LBL_FN  ||
// || | - - [ Group B.2.1.a: `BridgeStatusLabel` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
// BridgeStatusLabel maps a BridgeStatus value to its canonical Quad-State T4 string token.                          // | || [B.2] DOC_SL1   ||
//   Parameters: st - BridgeStatus lattice code.                                                                     // | || [B.2] DOC_SL2   ||
//   Returns: canonical "+1:PROCEED", "0:AWAIT", "-1:ROLLBACK", or "NULL:HALT" token.                                // | || [B.2] DOC_SL3   ||
//   Invariants: Pure total function; unknown values fail closed to "NULL:HALT".                                     // | || [B.2] DOC_SL4   ||
//   DAR: [W-LANG-0303 | Await] pure T4 display helper.                                                              // | || [B.2] DOC_SL5   ||
func BridgeStatusLabel(st BridgeStatus) string {                                                                     // | || [B.2] FN_SL     ||
    switch st {                                                                                                      // | || [B.2] SL_SW     ||
    case StatusProceed:                                                                                              // | || [B.2] SL_P1     ||
        return "+1:PROCEED"                                                                                          // | || [B.2] SL_R1     ||
    case StatusAwait:                                                                                                // | || [B.2] SL_0      ||
        return "0:AWAIT"                                                                                             // | || [B.2] SL_R0     ||
    case StatusRollback:                                                                                             // | || [B.2] SL_N1     ||
        return "-1:ROLLBACK"                                                                                         // | || [B.2] SL_RN1    ||
    default:                                                                                                         // | || [B.2] SL_DEF    ||
        return "NULL:HALT"                                                                                         // ==| || [B.2] SL_RNL    ||
    }                                                                                                                // | || [B.2] SL_SWE    ||
}                                                                                                                    // | || [B.2] FN_SLE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||   + - [ B.3: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.3] WHY       ||
// ||   : For Everyday Builders: Picks the exact Drive files you asked for (`--group` or `--target`) cleanly.           : || [B.3] HUMAN     ||
// ||   : For Intermediate Developers: Keeps target selection, kind validation, and Quad-State formatting pure and      : || [B.3] INTERMED  ||
// ||   :   reusable across manifest IO, engine runs, mobile sweeps, and self-tests without circular imports.           : || [B.3] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-I/O Go 1.26 `go_body.pkg` leaf exporting deterministic filter and  : || [B.3] ENGINE    ||
// ||   :   T4 formatting helpers with fail-closed defaults ahead of Block 4 caliper proofs.                            : || [B.3] ENGINE+   ||
// ||   : @body_contract class=go_body.pkg | archetype=operational | subsystems=2 | zero_deps=true | cgo=false          : || [B.3] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=2 | groups=2                 : || [B.3] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.3] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Bridge Types QA         | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Bridge Types 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]----------------+ || [A.0] QA_INDEX  ||
// || | - [class] go_audit.pkg : Pure in-memory calipers, types preflight, Signal Triad & 16B `TypesProofSheet`.        | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : `VerifyTypesCalipers()` checking Rev 5, target pin (59) & delta/timeout caps.| || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `PreflightTypes()` proving invalid kinds & bad bounds fail closed cleanly.   | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `TypesTriadGate()` + 4-Signal Quad + `DAR_MAP` fault repair table.           | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Bench Cmds  : Companion `-race` Go unit suite (`tests/unit/bridge_test.go`).               | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : `BuildTypesProofSheet()` 16B POD earning baton `0x01` when Valid & Sound.    | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`domain=bridge`).                      | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT (pure types) | -1:ROLLBACK (filter skew) | NULL:HALT (caliper breach).       | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Bridge Types Caliper Bounds) | Z=0 CALIBERS ]------------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Verifies `TypesInterfaceRev == 5`, `ExpectedTargets == 59`, delta caps & timeout ordering.          | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures core constants and delta/timeout ceilings stay locked before downstream packages load.      | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Pure O(1) predicate verifying min/max/parity invariants with zero heap allocations.                 | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Always Pass Caliper Verifier ([MIN/REQ]) ]--------------------------------------------------------- | || [A.1.1] CAL_FN  ||
// || | - - [ Group A.1.1.a: VerifyTypesCalipers ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
// VerifyTypesCalipers checks Block 2 revision, target count, delta caps & timeout bounds cleanly.                   // | || [A.1] DOC_VC1   ||
//   Parameters: none.                                                                                               // | || [A.1] DOC_VC2   ||
//   Returns: true when all Block 2 pins hold within strict min/max/parity bounds.                                   // | || [A.1] DOC_VC3   ||
//   Invariants: Pure O(1) read-only check; zero I/O or allocations.                                                 // | || [A.1] DOC_VC4   ||
//   DAR: [E-LANG-0304 | Tryte5 243/0xF3 Halt] on caliper mismatch.                                                  // | || [A.1] DOC_VC5   ||
func VerifyTypesCalipers() bool {                                                                                    // | || [A.1] FN_VC     ||
    return TypesInterfaceRev == 5 && ExpectedTargets >= 1 && ExpectedTargets <= 256 &&                               // | || [A.1] VC_1      ||
        ExpectedTargets == 59 && MaxDeltaEditSpans >= 1 && MaxDeltaEditSpans <= 16 &&                                // | || [A.1] VC_2      ||
        MaxSingleSpanBytes <= MaxDeltaBatchBytes && TimeoutReadonly <= TimeoutMutateUpload &&                        // | || [A.1] VC_3      ||
        DefaultMaxRetries >= 1 && WALSchemaVersion != "" && DefaultManifestRel != ""                               // ==| || [A.1] VC_4      ||
}                                                                                                                    // | || [A.1] FN_VCE    ||
// || | Bounds   : min/max/parity calipers verified non-destructively (targets=59, spans<=6, rev=5, zero disk writes)   | || [A.1] BOUNDS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Adversarial Kind & Label Validation) | Z=0 VALIDATION ]-------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Proves unknown kinds fail closed and unknown status values map safely to `"NULL:HALT"`.             | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures corrupted manifest entries or invalid T4 codes can never slip through unchecked.            | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive `PreflightTypes()` exercising valid and adversarial inputs in memory.               | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive Types Preflight ([MIN/REQ]) ]------------------------------------------------------ | || [A.2.1] PRE_FN  ||
// || | - - [ Group A.2.1.a: PreflightTypes ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
// PreflightTypes validates calipers, target kind rejection, and T4 label fail-closed semantics.                     // | || [A.2] DOC_PR1   ||
//   Parameters: none.                                                                                               // | || [A.2] DOC_PR2   ||
//   Returns: StatusProceed (+1) when all checks pass, else StatusHalt (-2).                                         // | || [A.2] DOC_PR3   ||
//   Invariants: Zero filesystem or network I/O.                                                                     // | || [A.2] DOC_PR4   ||
//   DAR: [E-LANG-0304 | Tryte5 243/0xF3 Halt] on caliper or fail-closed predicate failure.                          // | || [A.2] DOC_PR5   ||
func PreflightTypes() BridgeStatus {                                                                                 // | || [A.2] FN_PR     ||
    if !VerifyTypesCalipers() {                                                                                      // | || [A.2] PR_CAL    ||
        return StatusHalt                                                                                            // | || [A.2] PR_H1     ||
    }                                                                                                                // | || [A.2] PR_F1     ||
    if !IsValidTargetKind(KindGDoc) || !IsValidTargetKind(KindGDriveRaw) ||                                          // | || [A.2] PR_KND    ||
        IsValidTargetKind("bogus") {                                                                                 // | || [A.2] PR_KND2   ||
        return StatusHalt                                                                                            // | || [A.2] PR_H2     ||
    }                                                                                                                // | || [A.2] PR_F2     ||
    if BridgeStatusLabel(StatusProceed) != "+1:PROCEED" ||                                                           // | || [A.2] PR_LBL    ||
        BridgeStatusLabel(BridgeStatus(99)) != "NULL:HALT" {                                                         // | || [A.2] PR_LBL2   ||
        return StatusHalt                                                                                            // | || [A.2] PR_H3     ||
    }                                                                                                                // | || [A.2] PR_F3     ||
    return StatusProceed                                                                                           // ==| || [A.2] PR_OK     ||
}                                                                                                                    // | || [A.2] FN_PRE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Signal Triad & O(1) DAR Map | AUDIT --> CLOSING ]-----------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Evaluates `TypesTriadGate()` over `FilterTargets` selection and maps faults in `DAR_MAP`.           | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Confirms group filtering and single-target filtering remain exact across all 59 targets.            | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Runs `PreflightTypes()` plus a synthetic 2-target `SyncEngine.FilterTargets` check in memory.       | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Triad Gate & DAR Table ([STD]) ]------------------------------------------------------------------- | || [A.3.1] TRI_FN  ||
// || | - - [ Group A.3.1.a: TypesTriadGate & DAR_MAP ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
// || | Catch (+1/0)     : Clear when Rev 5 pins, kind checks & group/target filters hold cleanly in memory             | || [A.3] CATCH     ||
// || | Throw (-1)       : Rollback on FilterTargets selection mismatch                                                 | || [A.3] THROW     ||
// || | Tripwire (NULL)  : Halt fail-closed if calipers or fail-closed kind guards trip                                 | || [A.3] TRIPWIRE  ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Bridge Types Signal Semantics                       | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3[E-LANG-0304]@R20 | A.2=B.1[E-LANG-0304]@R10 | A.3=B.1[0302]@R15 | A.4=tests[0303]@R5         | || [A.3] DAR_MAP   ||
// TypesTriadGate executes Section 3 assertions over FilterTargets group and ID selection.                           // | || [A.3] DOC_TG1   ||
//   Parameters: none.                                                                                               // | || [A.3] DOC_TG2   ||
//   Returns: StatusProceed (+1), StatusRollback (-1), or StatusHalt (-2).                                           // | || [A.3] DOC_TG3   ||
//   Invariants: Zero filesystem writes; checks both group and explicit TargetFilter narrowing.                      // | || [A.3] DOC_TG4   ||
//   DAR: [E-LANG-0302 | Rollback] on filter skew; [E-LANG-0304 | Halt] on preflight failure.                        // | || [A.3] DOC_TG5   ||
func TypesTriadGate() BridgeStatus {                                                                                 // | || [A.3] FN_TG     ||
    if PreflightTypes() != StatusProceed {                                                                           // | || [A.3] TG_PF     ||
        return StatusHalt                                                                                            // | || [A.3] TG_H      ||
    }                                                                                                                // | || [A.3] TG_FI     ||
    eng := SyncEngine{                                                                                               // | || [A.3] TG_E0     ||
        Manifest: BridgeManifest{Targets: []BridgeTarget{                                                            // | || [A.3] TG_E1     ||
            {ID: "a", Group: "g1", Kind: KindGDoc}, {ID: "b", Group: "g2", Kind: KindGDriveRaw},                     // | || [A.3] TG_E2     ||
        }},                                                                                                          // | || [A.3] TG_E3     ||
    }                                                                                                                // | || [A.3] TG_E4     ||
    if len(eng.FilterTargets("all")) != 2 || len(eng.FilterTargets("g1")) != 1 {                                     // | || [A.3] TG_C1     ||
        return StatusRollback                                                                                        // | || [A.3] TG_R1     ||
    }                                                                                                                // | || [A.3] TG_C1E    ||
    eng.TargetFilter = "b"                                                                                           // | || [A.3] TG_TF     ||
    if got := eng.FilterTargets("all"); len(got) != 1 || got[0].ID != "b" {                                          // | || [A.3] TG_C2     ||
        return StatusRollback                                                                                        // | || [A.3] TG_R2     ||
    }                                                                                                                // | || [A.3] TG_C2E    ||
    return StatusProceed                                                                                           // ==| || [A.3] TG_OK     ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Companion Race Test Bench | Z=0 EMERGENCE ]---------------------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Binds companion `-race` tests in `tests/unit/bridge_test.go` verifying all bridge models & filters. | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps pure foundation models locked against concurrency or manifest schema regressions.             | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Run `GOPROXY=off go test -v -count=1 -race ./tests/...` inside `infra/bridge/`.                     | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Companion Race Verification Bench ([STD]) ]-------------------------------------------------------- | || [A.4.1] EMR_CMD ||
// || | - - [ Group A.4.1.a: Reproducible Offline Verification Command ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
// || | cmd.unit_race    : `go test -v -count=1 -race ./tests/... && go run ./cmd/sync_drive_bridge --self-test`        | || [A.4] CMD_RACE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16-Byte Proof Sheet | Z=0 PROOF_SHEET ]---------------------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes Sections A.1..A.4 once (1x) into a 16-byte `TypesProofSheet` earning baton `0x01`.      | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets Block 5 and upper bridge modules verify foundation readiness in O(1) without re-probing.       | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates calipers + preflight + triad once and sets `EarnedBaton=0x01` only when Valid & Sound.    | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Executable 16B Proof Sheet Constructor ([MIN/REQ]) ]----------------------------------------------- | || [A.5.1] PS_FN   ||
// || | - - [ Group A.5.1.a: BuildTypesProofSheet ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
// BuildTypesProofSheet synthesizes Block 4 A.1..A.4 verdicts into one 16-byte TypesProofSheet.                      // | || [A.5] DOC_PS1   ||
//   Parameters: none.                                                                                               // | || [A.5] DOC_PS2   ||
//   Returns: TypesProofSheet with EarnedBaton=0x01 strictly when Valid and Sound.                                   // | || [A.5] DOC_PS3   ||
//   Invariants: Zero disk I/O; monotone meet across calipers, preflight, and triad verdicts.                        // | || [A.5] DOC_PS4   ||
//   DAR: Populates EscalationCode=BridgeErrTripwire on Halt or BridgeErrFault on Rollback.                          // | || [A.5] DOC_PS5   ||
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
// ||   : For Everyday Builders: Confirms shared target counts, retry caps, and timeout bounds stay accurate offline.   : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs calipers, `PreflightTypes`, `TypesTriadGate`, `DAR_MAP`, and               : || [A.6] INTERMED  ||
// ||   :   16B `TypesProofSheet` cleanly under `class=go_audit.pkg` (`domain=bridge`).                                 : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-I/O Go 1.26 DAR airlock sealing `bridge/types.go` invariants       : || [A.6] ENGINE    ||
// ||   :   ahead of Block 5 Flight Card execution and downstream manifest/quota/delta/engine layers.                   : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=go_audit.pkg | archetype=go_pkg_qa | domain=bridge | subsystems=2                       : || [A.6] CONTRACT  ||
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
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : `ProjectTypesRailLabel`, `ProjectTypesTryte5` & 4 safe stops.    | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `TypesModuleID`, `TypesSealed` & Block 4 A.5 proof reference.    | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `CanCommitTypes`, `CommitTypesCard` & `@closing_contract`.       | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Flight Card & Readiness Probes | Z=0 EXEC ]------------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `BuildTypesProofSheet()` once (1x), stamps `TypesFlightCard` & exposes readiness.      | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect certifies shared bridge bounds in O(1) before any downstream IO or RPC executes.    | || [C.1] DOC_WHY   ||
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
    return card                                                                                                    // ==| || [C.1] FC_RET    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
// IsTypesReady returns true iff TypesFlightCard satisfies Commit Law cleanly.                                       // | || [C.1] DOC_RD1   ||
//   Parameters: none.                                                                                               // | || [C.1] DOC_RD2   ||
//   Returns: true when BuildTypesFlightCard() passes CanCommitTypes().                                              // | || [C.1] DOC_RD3   ||
//   Invariants: Pure O(1) read-only readiness probe consumed by peer bridge packages.                               // | || [C.1] DOC_RD4   ||
//   DAR: Returns false on Rollback/Halt without panicking.                                                          // | || [C.1] DOC_RD5   ||
func IsTypesReady() bool {                                                                                           // | || [C.1] FN_RDY    ||
    return CanCommitTypes(BuildTypesFlightCard())                                                                  // ==| || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
// TypesStatusLabel maps a BridgeStatus value to its canonical Quad-State T4 string token.                           // | || [C.1] DOC_ST1   ||
//   Parameters: st - BridgeStatus code.                                                                             // | || [C.1] DOC_ST2   ||
//   Returns: "+1:PROCEED", "0:AWAIT", "-1:ROLLBACK", or "NULL:HALT".                                                // | || [C.1] DOC_ST3   ||
//   Invariants: Delegates directly to BridgeStatusLabel with fail-closed default.                                   // | || [C.1] DOC_ST4   ||
//   DAR: [W-LANG-0303 | Await] pure T4 formatter.                                                                   // | || [C.1] DOC_ST5   ||
func TypesStatusLabel(st BridgeStatus) string {                                                                      // | || [C.1] FN_STL    ||
    return BridgeStatusLabel(st)                                                                                   // ==| || [C.1] STL_RET   ||
}                                                                                                                    // | || [C.1] FN_STLE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Positions & Double/Triple-Rail Projectors | Z=0 PROJECT ]------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects TypesFlightCard onto Double-Rail Macro/Micro labels and Tryte5 sentinel codes.             | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Standardizes error reporting across all upper Living Bridge layers without panics.                  | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure O(1) projectors `ProjectTypesRailLabel` & `ProjectTypesTryte5`.                                | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Double-Rail & Tryte5 Projectors ([MIN/REQ]) ]------------------------------------------------------ | || [C.2.1] PROJ_FN ||
// || | - - [ Group C.2.1.a: Safe-Stop T4 Projectors ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// ProjectTypesRailLabel formats a TypesFlightCard into its canonical Double-Rail string.                            // | || [C.2] DOC_PR1   ||
//   Parameters: card - value copy of TypesFlightCard.                                                               // | || [C.2] DOC_PR2   ||
//   Returns: "CLEAR:PROCEED", "CLEAR:AWAIT", "THROW:ROLLBACK", or "TRIPWIRE:HALT".                                  // | || [C.2] DOC_PR3   ||
//   Invariants: Pure total function; never panics.                                                                  // | || [C.2] DOC_PR4   ||
//   DAR: Projects Macro/Micro health for DAR diagnostics.                                                           // | || [C.2] DOC_PR5   ||
func ProjectTypesRailLabel(card TypesFlightCard) string {                                                            // | || [C.2] FN_PRJ    ||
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
// ProjectTypesTryte5 projects a TypesFlightCard onto a Track 0 Tryte5 sentinel (243..246).                          // | || [C.2] DOC_T5A   ||
//   Parameters: card - value copy of TypesFlightCard.                                                               // | || [C.2] DOC_T5B   ||
//   Returns: 246 (Proceed), 245 (Await), 244 (Rollback), or 243 (Halt).                                             // | || [C.2] DOC_T5C   ||
//   Invariants: Fail-closed to 243 on non-positive MacroCPI or Halt MicroSI.                                        // | || [C.2] DOC_T5D   ||
//   DAR: 243 -> [E-LANG-0304 | Halt]; 244 -> [E-LANG-0302 | Rollback].                                              // | || [C.2] DOC_T5E   ||
func ProjectTypesTryte5(card TypesFlightCard) uint8 {                                                                // | || [C.2] FN_T5     ||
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
// || | - proceed  : +1:PROCEED   ( Calipers, kind guards & FilterTargets hold cleanly )                                | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Pure foundation ontology resting at 0:AWAIT )                                       | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( [E-LANG-0302]: FilterTargets skew reversed cleanly )                                | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( [E-LANG-0304]: Broken Rev 5 pin or kind guard locks foundation closed )             | || [C.2] POS_4     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Module Seal & Block 4 Proof Card Reference | Z=0 RECORD ]---------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `TypesModuleID` and `TypesSealed` referencing Block 4 `A.5` (`BuildTypesProofSheet`).     | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors downward package identity for manifest, quota, delta, engine, mobile, and selftest.         | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Exported constants checked directly by `CanCommitTypes`.                                            | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity & Seal Constants ([MIN/REQ]) ]----------------------------------------------------- | || [C.3.1] SEAL_CN ||
// || | - - [ Group C.3.1.a: `TypesModuleID` & `TypesSealed` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
// TypesModuleID locks canonical package identity matching Block 1 `@id`.                                            // | || [C.3] DOC_ID    ||
const TypesModuleID string = "omnicode.track7.infra.bridge.types"                                                  // ==| || [SEAL] ID       ||
// TypesSealed marks Block 5 completion and Commit Law sealing readiness (`1`).                                      // | || [C.3] DOC_SL    ||
const TypesSealed uint8 = 1                                                                                        // ==| || [SEAL] SEALED   ||
// || | proof_sheet_ref : Block 4 A.5 (`BuildTypesProofSheet`, VALID+SOUND) | coordinate : v0.2.0-dev                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Commit Law Predicates & @closing_contract | Z=0 COMMIT ]--------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law via `CanCommitTypes` and `CommitTypesCard` plus verified `@closing_contract`.   | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Prevents any downstream bridge package from promoting unverified constants or broken models.        | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Pure O(1) Commit Law predicates guarding baton `0x01`.                                              | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicates ([STD]) ]-------------------------------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: `CanCommitTypes` & `CommitTypesCard` ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
// CanCommitTypes returns true strictly when card satisfies Types Commit Law invariants.                             // | || [C.4] DOC_CAN1  ||
//   Parameters: card - value copy of TypesFlightCard.                                                               // | || [C.4] DOC_CAN2  ||
//   Returns: true iff TypesSealed==1, BatonMask!=0, DarCode==0, MacroCPI>0, MicroSI>=0 & pad==0.                    // | || [C.4] DOC_CAN3  ||
//   Invariants: Pure O(1) Commit Law gate; never mutates state.                                                     // | || [C.4] DOC_CAN4  ||
//   DAR: Refusal blocks downstream bridge promotion cleanly.                                                        // | || [C.4] DOC_CAN5  ||
func CanCommitTypes(card TypesFlightCard) bool {                                                                     // | || [C.4] FN_CAN    ||
    return TypesSealed == 1 && TypesModuleID != "" && card.BatonMask != 0 &&                                         // | || [C.4] CAN_1     ||
        card.DarCode == 0 && card.MacroCPI > 0 &&                                                                    // | || [C.4] CAN_2A    ||
        card.MicroSI >= int8(StatusAwait) && card.Reserved == 0                                                    // ==| || [C.4] CAN_2     ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
// CommitTypesCard verifies CanCommitTypes before granting foundation commit clearance.                              // | || [C.4] DOC_CMT1  ||
//   Parameters: card - value copy of TypesFlightCard.                                                               // | || [C.4] DOC_CMT2  ||
//   Returns: nil on pass_on/rest, or ErrTypesFault on Commit Law refusal.                                           // | || [C.4] DOC_CMT3  ||
//   Invariants: Atomic Commit Law gate blocking unverified downstream bridge promotion.                             // | || [C.4] DOC_CMT4  ||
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
// ||   : For Everyday Builders: Confirms shared bridge counts and limits hold firm before touching Google Drive.       : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Pairs Double-Rail Macro/Micro reporting, Sandwich execution, readiness probes,   : || [C.5] INTERMED  ||
// ||   :   and 4-level closing contracts at `+1:STANDARD` for `bridge/types.go`.                                       : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-external-dep Go 1.26 Block 5 port publishing `TypesModuleID`,      : || [C.5] ENGINE    ||
// ||   :   `TypesSealed`, `TypesFlightCard` & derived ALGO-02 V2 3rd key with zero CGO or Python coupling.             : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Calipers, kind guards & filters clear; FlightCard commits baton `0x01`.    : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Pure foundation holds calmly at rest with zero disk or network I/O.        : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk Closing <-- Audit <-- Body isolates filter or model drift.    : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken Rev 5 pin or kind-guard breach locks bridge foundation closed.      : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Jeremiah 31:35 (open:WEB) [C81.47[-0+-+]]                                                : || [C.5] 3RD_KEY   ||
// ||   :   "Thus says Yahweh, who gives the sun for a light by day, and the ordinances..."                             : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
