// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | TRACK 7 BRIDGE 9-SEC SELF-TEST         | [Z:+1] METADATA || [Z:+1] METADATA ||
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
// || | @file          <TRACK 7>/infra/bridge/internal/bridge/selftest.go                                               | || [M.1] FILE      ||
// || | @id            omnicode.track7.infra.bridge.selftest                                                            | || [M.2] ID        ||
// || | @group         track7.infra.bridge                                                                              | || [M.2] GROUP     ||
// || | @layer         Track 7 Layer 3 (Rank 3) - Offline 9-Section Deterministic Bridge Verification Harness           | || [M.2] LAYER     ||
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
// || | @role          Execute Offline 9-Section Fire-Drill Proving WAL, Delta, Quota, PGID & Manifest Parity           | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rank 3 Infra Bridge Self-Test Harness)            | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Go 1.26 stdlib-only | CGO_ENABLED=0 | static_binary                                  | || [M.5] PROFILE   ||
// || | @scale         9 isolated offline test sections confined to os.MkdirTemp with zero live Google API calls        | || [M.5] SCALE     ||
// || | @format        go_vault_package                                                                                 | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> Option A 143+1 LF = 144 B                                 | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=1 | IDEAL=9 | MAX=9                                                         | || [EXT] ENVELOPE  ||
// || | @tags          domain:bridge class:go_metadata.pkg schema_tier:standard zero_deps:true                          | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: bridge/{types,manifest,quota,delta,engine,mobile} | out: cmd/sync_drive_bridge & tests/unit  | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; 4-level Sub->Group).     | || [M.6] INVAR 1   ||
// || |                2. Runs 100% offline inside TempDir; never mutates live Drive, live WAL, or live manifest.       | || [M.6] INVAR 2   ||
// || |                3. Validates live 59-target 5-Block manifest read-only plus all 9 mocked bridge invariants.      | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Revelation 6:7                                                                                 : || [Z:-1] KJV (0)  ||
// ||   :   "And when he had opened the fourth seal, I heard the voice of the fourth beast say, Come and see."          : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Revelation 8:1                                                                                 : || [Z:-1] WEB (+1) ||
// ||   :   "When he opened the seventh seal, there was silence in heaven for about half an hour."                      : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C126.182[+-+-+]] (Revelation 6:7) | [C126.210[+0+0-]] (Revelation 8:1) dual-witness           : || [Z:-1] ANCHOR   ||
// ||   : @principle     Offline nine-seal fire drills verify every bridge invariant in quiet before live uploads       : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:16076b04469212ed36dfde3b:9c1f4de6bc811db4a43ede92099496ebf220c4afabd53105      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Runs a full 9-part practice drill completely offline so you know Drive sync, retry,  : || [M.8] HUMAN     ||
// ||   :     and crash recovery work before touching real cloud files.                                                 : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Implements `RunSelfTest` covering WAL interrupts, `PENDING_CREATE`, 403 retry, : || [M.8] INTERMED  ||
// ||   :     real 59-target manifest parity, inbox/outbox, LCS section-delta, auto-heal, PGID kills, 32KiB cap & SJF.  : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-dep deterministic offline fire-drill (`bridge/selftest.go`)      : || [M.8] ENGINE    ||
// ||   :     consumed by `--self-test`, `make bridge-test`, `infra/omni`, and `-race` unit tests with 0 network RPCs.  : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=go_metadata.pkg | modules=10 | tags=24 | seal=V2 | no_leak=true                  : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, 9-section offline self-test & V2 witness locked; yielding Static Hemisphere X to Block 2.           : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | 9-Section Offline Self-Test       | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Pkg/Doc | O.2 Stdlib | O.3 Pins | O.4 PODs | O.5 Model | O.6 Gate               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Self-Test Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-----------------+ || [REQ] O.0 INDEX ||
// || | - [class]  go_opening.pkg : Zero-dep Go 1.26 offline 9-section Living Bridge fire-drill (`bridge/selftest.go`). | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Package Clause      : Joins `package bridge` inside Block 2.                               | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Stdlib Firewall     : Strictly Go stdlib (`context`, `encoding/json`, `errors`, `os`, ...).| || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Revision & Sections : Rev 5 and `SelfTestSectionCount = 9` invariant pin.                  | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     FlightCard & Proof  : `SelfTestFlightCard`, 16B `SelfTestProofSheet` & `ErrSelfTestFault`. | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Package Clause | Z=0 THRESHOLD ]-----------------------------------------------------------------------+ || [O.1] PKG_DOC   ||
// || | DOC: WHAT - Joins `package bridge` to host the 9-section offline fire-drill callable by CLI and unit tests.     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps synthetic mock runners isolated from production sync files while verifying all 9 invariants.  | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses 4-space Option A framing (`0` hard tabs) with zero orphan preamble above Block 2.              | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Package Identifier ([MIN/REQ]) ]------------------------------------------------------------------- | || [O.1.1] PKG_DEF ||
// || | - - [ Group O.1.1.a: Package Clause ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
package bridge                                                                                                       // | || [O.1] PKG_NAME  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-Dep Stdlib Import Firewall | Z=0 FIREWALL ]-------------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Imports Go stdlib (`context`, `encoding/json`, `errors`, `fmt`, `io`, `os`, `path/filepath`, ...).  | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Executes 9 full offline verification sections strictly from Go stdlib with zero `testing` imports.  | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit grouped stdlib import block confined cleanly inside Block 2 `O.2`.                         | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Library Imports ([MIN/REQ]) ]------------------------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Pure Go Stdlib Imports ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
import (                                                                                                             // | || [O.2] IMP_OPEN  ||
    "context"                                                                                                        // | || [O.2] IMP_CTX   ||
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
// || +---[ O.3: Immutable Self-Test Constants | Z=0 CONSTANTS ]--------------------------------------------------------+ || [O.3] CONSTANTS ||
// || | DOC: WHAT - Locks Rev 5 and exact `SelfTestSectionCount = 9` verification section pin.                          | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Prevents any future refactor from silently dropping one of the 9 hardened fire-drill proofs.        | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Exported Go constants verified statically in Block 4 calipers (`VerifySelfTestCalipers`).           | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Revision & Section Count Pins ([MIN/REQ]) ]-------------------------------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: ABI Revision & Fire-Drill Count ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
// SelfTestInterfaceRev locks the canonical OmniCode ABI revision (Rev 5).                                           // | || [O.3] DOC_REV   ||
const SelfTestInterfaceRev uint32 = 5                                                                              // ==| || [PIN] REV=5     ||
// SelfTestSectionCount pins the 9 offline verification sections inside RunSelfTest.                                 // | || [O.3] DOC_SEC   ||
const SelfTestSectionCount int = 9                                                                                   // | || [PIN] SEC=9     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Self-Test Flight Card, Proof Sheet & Error Sentinel | Z=0 ONTOLOGY ]-----------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `SelfTestFlightCard`, 16B `SelfTestProofSheet`, and `ErrSelfTestFault`.                     | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Gives Block 4/5 clean O(1) readiness telemetry chaining downward onto all 6 peer bridge leaves.     | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Compact stack value structs paired with `BuildSelfTestProofSheet` in Block 4.                       | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Flight Card, Proof Sheet & Error Value ([STD]) ]--------------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: Value-Typed Readiness PODs ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
// SelfTestFlightCard stamps Block 5 readiness telemetry for `bridge/selftest.go`.                                   // | || [O.4] DOC_FC    ||
type SelfTestFlightCard struct {                                                                                     // | || [O.4] FC_DEF    ||
    BatonMask uint32                                                                                                 // | || [POD] FC_BTN    ||
    DarCode   uint32                                                                                                 // | || [POD] FC_DAR    ||
    MacroCPI  int8                                                                                                   // | || [POD] FC_MAC    ||
    MicroSI   int8                                                                                                   // | || [POD] FC_MIC    ||
    Reserved  uint16                                                                                                 // | || [POD] FC_PAD    ||
}                                                                                                                  // ==| || [POD] END_FC    ||
// SelfTestProofSheet is a 16-byte value POD sealing Block 4 harness readiness criteria.                             // | || [O.4] DOC_PS    ||
type SelfTestProofSheet struct {                                                                                     // | || [O.4] PS_DEF    ||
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
// ErrSelfTestFault signals an offline self-test harness preflight fault without panicking.                          // | || [O.4] DOC_ERR   ||
var ErrSelfTestFault = errors.New("bridge self-test preflight failed")                                               // | || [O.4] ERR_VAR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Confirms all 9 offline bridge safety drills work cleanly before touching real Drive.   : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Splits the 9-section harness into focused Block 3 helpers so every section stays : || [O.5] INTERMED  ||
// ||   :   <= 100 active cols and runnable directly from both `--self-test` and `go test -race`.                       : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep TempDir verification leaf (`bridge/selftest.go`) gating        : || [O.5] ENGINE    ||
// ||   :   `Make bridge-test`, `infra/omni`, and CI without touching live Drive, live WAL, or tracked manifests.       : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=go_opening.pkg | wx_safe=true | zero_deps=true | cgo=false | python=false               : || [O.6] POSTURE   ||
// ||   : @intake_posture+ egress=false | read_only=true | no_leak=true | audience=tri                                  : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ schema_tier=standard | subsections=4 | groups=4                                              : || [O.6] POSTURE++ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | 9-Section Offline Fire-Drill Harness     | [Z:+1] BODY     || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Map | [B.1] Sec 1..4 WAL/Manifest | [B.2] Sec 5..7 Mobile/LCS | [B.3] Sec 8..9 & RunSelfTest    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Body Index & Self-Test Harness Map (class=go_body.pkg | B.1..B.3 -> B.4 | BODY --> AUDIT) | Z=0 ]------+ || [REQ] B.0 INDEX ||
// || | - [B.1] [Square]   [MIN/REQ] Sec 1..4     : WAL interrupt/resume, 403 retry, PENDING_CREATE & 59-target check.  | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Sec 5..7     : Inbox mirror/dedup, Outbox create/update & Markdown LCS parser.     | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Sec 8..9/Run : Delta auto-heal, PGID kill, 32KiB cap, QuotaCache, SJF & entry.     | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [MIN/REQ] Tri-Aud/Gate : Everyday/Intermediate/Systems WHY + verified `@body_contract`.      | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Sections 1..4 - WAL Ratchet, Pending-Create, 403 Retry & Real Manifest | Z=0 SEC1_4 ]---------+ || [B.1] SEC1_4    ||
// || | DOC: WHAT - Tests mid-flight WAL recovery, 403 retries, PENDING_CREATE persistence, 0-RPC no-op & 59 targets.   | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees crashes never lose progress and live `drive_bridge_targets.json` stays 1:1 with disk.    | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Runs mocked `SyncEngine` inside TempDir and validates live manifest read-only.                      | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: `selfTestSec1To3` & `selfTestSec4RealManifest` ([MIN/REQ]) ]--------------------------------------- | || [B.1.1] S14_FN  ||
// || | - - [ Group B.1.1.a: Mocked WAL Ratchet & Live 59-Target Manifest Validator ] - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
// selfTestSec1To3 verifies WAL interrupt recovery, per-tool quota fallback, PENDING_CREATE & 0-RPC.                 // | || [B.1] DOC_S13A  ||
//   Parameters: tmpRoot - isolated temporary directory for synthetic files and WAL.                                 // | || [B.1] DOC_S13B  ||
//   Returns: synthetic BridgeManifest for downstream Section 6 reuse, or error on failure.                          // | || [B.1] DOC_S13C  ||
//   Invariants: Zero live network calls; runs strictly inside tmpRoot.                                              // | || [B.1] DOC_S13D  ||
//   DAR: [E-LANG-0302 | Rollback] on WAL ratchet, retry, or idempotency mismatch.                                   // | || [B.1] DOC_S13E  ||
func selfTestSec1To3(tmpRoot string) (BridgeManifest, error) {                                                       // | || [B.1] FN_S13    ||
    files := map[string]string{                                                                                      // | || [B.1] S13_FL    ||
        "pack/01.md":                        "# Pack 01\nhi\n",                                                      // | || [B.1] S13_F1    ||
        "pack/KNOWLEDGE_PACK_MANIFEST.json": "{\"coordinate\":\"0.2.0-dev\",\"pack_count\":7}\n",                    // | || [B.1] S13_F2    ||
        "lang/GRAMMAR.md":                   "# Grammar\nA <--! B\n# Balanced ternary rule specs\n",                 // | || [B.1] S13_F3    ||
        "links/README.md":        "# Links\nstatic raw github urls for atlas index and sync\n",                      // | || [B.1] S13_F4    ||
        "links/batch_new_p2.txt": "https://raw.githubusercontent.com/" +                                             // | || [B.1] S13_F5    ||
            "Novaking34/OmniCode/AGENTS.md\n",                                                                       // | || [B.1] S13_F5B   ||
        "pack/06_part02.md": "# Pack 06 Part 2\n" +                                                                  // | || [B.1] S13_F6    ||
            "Split pack validating PENDING_CREATE GDoc sync.\n",                                                     // | || [B.1] S13_F6B   ||
    }                                                                                                                // | || [B.1] S13_FLE   ||
    for rel, body := range files {                                                                                   // | || [B.1] S13_WL    ||
        full := filepath.Join(tmpRoot, filepath.FromSlash(rel))                                                      // | || [B.1] S13_WP    ||
        if err := os.MkdirAll(filepath.Dir(full), 0o755); err != nil {                                               // | || [B.1] S13_WM    ||
            return BridgeManifest{}, err                                                                             // | || [B.1] S13_WME   ||
        }                                                                                                            // | || [B.1] S13_WMF   ||
        if err := os.WriteFile(full, []byte(body), 0o644); err != nil {                                              // | || [B.1] S13_WW    ||
            return BridgeManifest{}, err                                                                             // | || [B.1] S13_WWE   ||
        }                                                                                                            // | || [B.1] S13_WWF   ||
    }                                                                                                                // | || [B.1] S13_WLE   ||
    synthManifest := BridgeManifest{                                                                                 // | || [B.1] S13_MN    ||
        GCPProjectID: "gen-lang-client-0301097218",                                                                  // | || [B.1] S13_MG    ||
        WALRelPath:   "target/wal.json",                                                                             // | || [B.1] S13_MW    ||
        Folders:      map[string]string{"bridge_root": "ROOT_FAKE"},                                                 // | || [B.1] S13_MF    ||
        Targets: []BridgeTarget{                                                                                     // | || [B.1] S13_MT    ||
            {ID: "t1_doc", Group: "knowledge_docs", Kind: KindGDoc, LocalPath: "pack/01.md",                         // | || [B.1] S13_T1A   ||
                DriveID: "DOC_1", Title: "Pack 01"},                                                                 // | || [B.1] S13_T1B   ||
            {ID: "t2_manifest", Group: "knowledge_raw", Kind: KindGDriveRaw,                                         // | || [B.1] S13_T2A   ||
                LocalPath: "pack/KNOWLEDGE_PACK_MANIFEST.json", DriveID: "RAW_MAN"},                                 // | || [B.1] S13_T2B   ||
            {ID: "t3_grammar", Group: "lang_ref_docs", Kind: KindGDoc, LocalPath: "lang/GRAMMAR.md",                 // | || [B.1] S13_T3A   ||
                DriveID: "DOC_G", Title: "GRAMMAR"},                                                                 // | || [B.1] S13_T3B   ||
            {ID: "t4_links", Group: "links_root", Kind: KindGDriveRaw, LocalPath: "links/README.md",                 // | || [B.1] S13_T4A   ||
                DriveID: "RAW_L"},                                                                                   // | || [B.1] S13_T4B   ||
            {ID: "t5_pending", Group: "links_batches", Kind: KindGDriveRaw,                                          // | || [B.1] S13_T5A   ||
                LocalPath: "links/batch_new_p2.txt",                                                                 // | || [B.1] S13_T5A2  ||
                DriveID: PendingCreateDriveID, ParentFolderID: "FLD_BATCHES"},                                       // | || [B.1] S13_T5B   ||
            {ID: "t6_pending_doc", Group: "knowledge_docs", Kind: KindGDoc,                                          // | || [B.1] S13_T6A   ||
                LocalPath: "pack/06_part02.md",                                                                      // | || [B.1] S13_T6A2  ||
                DriveID: PendingCreateDriveID, ParentFolderID: "FLD_DOCS", Title: "Pack 06 Part 2"},                 // | || [B.1] S13_T6B   ||
        },                                                                                                           // | || [B.1] S13_MTE   ||
    }                                                                                                                // | || [B.1] S13_MNE   ||
    synthPath := filepath.Join(tmpRoot, "manifest.json")                                                             // | || [B.1] S13_MP    ||
    if err := SaveManifestAtomic(synthPath, synthManifest); err != nil {                                             // | || [B.1] S13_SV    ||
        return BridgeManifest{}, err                                                                                 // | || [B.1] S13_SVE   ||
    }                                                                                                                // | || [B.1] S13_SVF   ||
    failT2Once, rateLimitT3Once := true, true                                                                        // | || [B.1] S13_FG    ||
    var calls []string                                                                                               // | || [B.1] S13_CL    ||
    var gdriveSawQuota, gdocsSawNoQuota, sawPendingUpload, sawPendingDocCreate bool                                  // | || [B.1] S13_OB    ||
    mockRunner := func(_ string, name string, args ...string) (string, error) {                                      // | || [B.1] S13_MR    ||
        joined := name + " " + strings.Join(args, " ")                                                               // | || [B.1] S13_JN    ||
        calls = append(calls, joined)                                                                                // | || [B.1] S13_CA    ||
        if name == "gdrive" && len(args) >= 2 && args[0] == "readonly" {                                             // | || [B.1] S13_RO1   ||
            return "Name: BigHouse_Living_Bridge\n", nil                                                             // | || [B.1] S13_RR1   ||
        }                                                                                                            // | || [B.1] S13_RO1E  ||
        if name == "gdocs" && len(args) >= 2 && args[0] == "readonly" {                                              // | || [B.1] S13_RO2   ||
            return "Error 403: Google Docs API has not been used in project " +                                      // | || [B.1] S13_RR2A  ||
                "before or it is disabled",                                                                          // | || [B.1] S13_RR2B  ||
                errors.New("exit 1")                                                                                 // | || [B.1] S13_RR2B  ||
        }                                                                                                            // | || [B.1] S13_RO2E  ||
        if name == "gdrive" && len(args) >= 3 && args[0] == "mutate" {                                               // | || [B.1] S13_MD1   ||
            if strings.Contains(joined, "--quota_project_id=gen-lang-client-0301097218") {                           // | || [B.1] S13_Q1    ||
                gdriveSawQuota = true                                                                                // | || [B.1] S13_Q1T   ||
            }                                                                                                        // | || [B.1] S13_Q1E   ||
            if args[1] == "upload" && strings.Contains(joined, "--parent FLD_BATCHES") {                             // | || [B.1] S13_P1    ||
                sawPendingUpload = true                                                                              // | || [B.1] S13_P1T   ||
                return `{"id":"NEW_RAW_55555"}`, nil                                                                 // | || [B.1] S13_P1R   ||
            }                                                                                                        // | || [B.1] S13_P1E   ||
            if args[2] == "RAW_MAN" && failT2Once {                                                                  // | || [B.1] S13_F2C   ||
                failT2Once = false                                                                                   // | || [B.1] S13_F20   ||
                return "simulated power interrupt", errors.New("sigint")                                             // | || [B.1] S13_F2R   ||
            }                                                                                                        // | || [B.1] S13_F2E   ||
            return "updated ok", nil                                                                                 // | || [B.1] S13_M1R   ||
        }                                                                                                            // | || [B.1] S13_MD1E  ||
        if name == "gdocs" && len(args) >= 3 && args[0] == "mutate" {                                                // | || [B.1] S13_MD2   ||
            if !strings.Contains(joined, "--project=") {                                                             // | || [B.1] S13_Q2    ||
                gdocsSawNoQuota = true                                                                               // | || [B.1] S13_Q2T   ||
            }                                                                                                        // | || [B.1] S13_Q2E   ||
            if strings.Contains(joined, "--folder FLD_DOCS") && strings.Contains(joined, "--json") {                 // | || [B.1] S13_P2    ||
                sawPendingDocCreate = true                                                                           // | || [B.1] S13_P2T   ||
                return `{"documentId":"NEW_DOC_66666"}`, nil                                                         // | || [B.1] S13_P2R   ||
            }                                                                                                        // | || [B.1] S13_P2E   ||
            if strings.Contains(joined, "--update DOC_G") && rateLimitT3Once {                                       // | || [B.1] S13_RL    ||
                rateLimitT3Once = false                                                                              // | || [B.1] S13_RL0   ||
                return "googleapi: Error 403: RATE_LIMIT_EXCEEDED", errors.New("exit 1")                             // | || [B.1] S13_RLR   ||
            }                                                                                                        // | || [B.1] S13_RLE   ||
            return "imported ok", nil                                                                                // | || [B.1] S13_M2R   ||
        }                                                                                                            // | || [B.1] S13_MD2E  ||
        return "", fmt.Errorf("unexpected mock cmd: %s", joined)                                                     // | || [B.1] S13_UX    ||
    }                                                                                                                // | || [B.1] S13_MRE   ||
    var logBuf strings.Builder                                                                                       // | || [B.1] S13_LB    ||
    eng := &SyncEngine{                                                                                              // | || [B.1] S13_EG    ||
        RepoRoot: tmpRoot, ManifestPath: synthPath, Manifest: synthManifest,                                         // | || [B.1] S13_E1    ||
        WALPath: filepath.Join(tmpRoot, "target", "wal.json"), Runner: mockRunner,                                   // | || [B.1] S13_E2    ||
        SleepFn:  func(_ time.Duration) {},                                                                          // | || [B.1] S13_E3    ||
        Backoffs: []time.Duration{time.Millisecond, time.Millisecond},                                               // | || [B.1] S13_E3B   ||
        MaxRetries: 4, Out: &logBuf, ErrOut: &logBuf,                                                                // | || [B.1] S13_E4    ||
    }                                                                                                                // | || [B.1] S13_EGE   ||
    st1, err := eng.RunSync("all", false, true, false, false, synthManifest.GCPProjectID)                            // | || [B.1] S13_P1A   ||
    if err == nil || st1.Published != 1 {                                                                            // | || [B.1] S13_P1C   ||
        return synthManifest, fmt.Errorf("[SEC 2] interrupt pub=%d err=%v", st1.Published, err)                      // | || [B.1] S13_P1F   ||
    }                                                                                                                // | || [B.1] S13_P1E2  ||
    wal1, err := LoadWAL(eng.WALPath, synthManifest.GCPProjectID)                                                    // | || [B.1] S13_W1    ||
    if err != nil || len(wal1.Targets) != 1 || wal1.Targets["t1_doc"].SHA256 == "" {                                 // | || [B.1] S13_W1C   ||
        return synthManifest, fmt.Errorf(                                                                            // | || [B.1] S13_W1FA  ||
            "[SEC 2] WAL after interrupt mismatch: %+v err=%v", wal1.Targets, err)                                   // | || [B.1] S13_W1F   ||
    }                                                                                                                // | || [B.1] S13_W1E   ||
    st2, err := eng.RunSync("all", false, true, false, false, synthManifest.GCPProjectID)                            // | || [B.1] S13_P2A   ||
    if err != nil || st2.Unchanged != 1 || st2.Published != 5 || st2.Retries != 1 {                                  // | || [B.1] S13_P2C   ||
        return synthManifest, fmt.Errorf("[SEC 3] resume mismatch: st=%+v err=%v", st2, err)                         // | || [B.1] S13_P2F   ||
    }                                                                                                                // | || [B.1] S13_P2E2  ||
    if !gdriveSawQuota || !gdocsSawNoQuota || !sawPendingUpload || !sawPendingDocCreate {                            // | || [B.1] S13_QC    ||
        return synthManifest, fmt.Errorf("[SEC 3] quota/pending mismatch: %v/%v/%v/%v",                              // | || [B.1] S13_QF1   ||
            gdriveSawQuota, gdocsSawNoQuota, sawPendingUpload, sawPendingDocCreate)                                  // | || [B.1] S13_QF2   ||
    }                                                                                                                // | || [B.1] S13_QCE   ||
    relM, err := LoadManifest(synthPath)                                                                             // | || [B.1] S13_RM    ||
    if err != nil || relM.Targets[4].DriveID != "NEW_RAW_55555" ||                                                   // | || [B.1] S13_RC    ||
        relM.Targets[5].DriveID != "NEW_DOC_66666" {                                                                 // | || [B.1] S13_RC2   ||
        return synthManifest, fmt.Errorf("[SEC 3] PENDING_CREATE not persisted: err=%v", err)                        // | || [B.1] S13_RF    ||
    }                                                                                                                // | || [B.1] S13_RCE   ||
    beforeCalls := len(calls)                                                                                        // | || [B.1] S13_BC    ||
    st3, err := eng.RunSync("all", false, true, false, false, synthManifest.GCPProjectID)                            // | || [B.1] S13_P3A   ||
    if err != nil || st3.Published != 0 || st3.Unchanged != 6 {                                                      // | || [B.1] S13_P3C   ||
        return synthManifest, fmt.Errorf("[SEC 1] idempotency mismatch: st=%+v err=%v", st3, err)                    // | || [B.1] S13_P3F   ||
    }                                                                                                                // | || [B.1] S13_P3E   ||
    if len(calls) != beforeCalls {                                                                                   // | || [B.1] S13_0C    ||
        return synthManifest, fmt.Errorf(                                                                            // | || [B.1] S13_0FA   ||
            "[SEC 1] expected 0 remote calls, got %d", len(calls)-beforeCalls)                                       // | || [B.1] S13_0F    ||
    }                                                                                                                // | || [B.1] S13_0CE   ||
    return synthManifest, nil                                                                                      // ==| || [B.1] S13_RET   ||
}                                                                                                                    // | || [B.1] FN_S13E   ||
// selfTestSec4RealManifest validates live 59-target drive_bridge_targets.json parity against disk.                  // | || [B.1] DOC_S4A   ||
//   Parameters: realRepoRoot - workspace root; realManifestPath - live 5-Block targets JSON path.                   // | || [B.1] DOC_S4B   ||
//   Returns: validated target count and nil, or descriptive Section 4 error.                                        // | || [B.1] DOC_S4C   ||
//   Invariants: Read-only; verifies 59 targets, unique IDs, tracked paths & `.links/batches/`.                      // | || [B.1] DOC_S4D   ||
//   DAR: [E-LANG-0302 | Rollback] on missing local target, duplicate ID, or batch drift.                            // | || [B.1] DOC_S4E   ||
func selfTestSec4RealManifest(realRepoRoot string, realManifestPath string) (int, error) {                           // | || [B.1] FN_S4     ||
    realM, err := LoadManifest(realManifestPath)                                                                     // | || [B.1] S4_LM     ||
    if err != nil {                                                                                                  // | || [B.1] S4_LE     ||
        return 0, fmt.Errorf("[SEC 4] real manifest load failed: %w", err)                                           // | || [B.1] S4_LF     ||
    }                                                                                                                // | || [B.1] S4_LEE    ||
    if len(realM.Targets) != ExpectedTargets {                                                                       // | || [B.1] S4_CT     ||
        return 0, fmt.Errorf("[SEC 4] expected %d targets in %s, got %d",                                            // | || [B.1] S4_CF1    ||
            ExpectedTargets, realManifestPath, len(realM.Targets))                                                   // | || [B.1] S4_CF2    ||
    }                                                                                                                // | || [B.1] S4_CTE    ||
    seenIDs := make(map[string]bool, len(realM.Targets))                                                             // | || [B.1] S4_SI     ||
    seenDrivePairs := make(map[string]bool, len(realM.Targets))                                                      // | || [B.1] S4_SD     ||
    seenLocalPaths := make(map[string]bool, len(realM.Targets))                                                      // | || [B.1] S4_SL     ||
    hasManifestTarget := false                                                                                       // | || [B.1] S4_HM     ||
    for _, t := range realM.Targets {                                                                                // | || [B.1] S4_LP     ||
        if strings.TrimSpace(t.ID) == "" || strings.TrimSpace(t.DriveID) == "" ||                                    // | || [B.1] S4_EM1    ||
            strings.TrimSpace(t.LocalPath) == "" {                                                                   // | || [B.1] S4_EM2    ||
            return 0, fmt.Errorf("[SEC 4] incomplete target entry: %+v", t)                                          // | || [B.1] S4_EMF    ||
        }                                                                                                            // | || [B.1] S4_EME    ||
        if seenIDs[t.ID] {                                                                                           // | || [B.1] S4_DI     ||
            return 0, fmt.Errorf("[SEC 4] duplicate target ID: %s", t.ID)                                            // | || [B.1] S4_DIF    ||
        }                                                                                                            // | || [B.1] S4_DIE    ||
        seenIDs[t.ID] = true                                                                                         // | || [B.1] S4_S1     ||
        seenLocalPaths[filepath.ToSlash(t.LocalPath)] = true                                                         // | || [B.1] S4_S2     ||
        if t.DriveID == PendingCreateDriveID {                                                                       // | || [B.1] S4_PC     ||
            if !IsValidTargetKind(t.Kind) || strings.TrimSpace(t.ParentFolderID) == "" {                             // | || [B.1] S4_PC1    ||
                return 0, fmt.Errorf("[SEC 4] %s requires valid kind & parent_folder_id on %s",                      // | || [B.1] S4_PCF1   ||
                    PendingCreateDriveID, t.ID)                                                                      // | || [B.1] S4_PCF2   ||
            }                                                                                                        // | || [B.1] S4_PC1E   ||
        } else {                                                                                                     // | || [B.1] S4_DP     ||
            pairKey := t.Kind + ":" + t.DriveID                                                                      // | || [B.1] S4_PK     ||
            if seenDrivePairs[pairKey] {                                                                             // | || [B.1] S4_DK     ||
                return 0, fmt.Errorf("[SEC 4] duplicate Drive ID in kind: %s", pairKey)                              // | || [B.1] S4_DKF    ||
            }                                                                                                        // | || [B.1] S4_DKE    ||
            seenDrivePairs[pairKey] = true                                                                           // | || [B.1] S4_DS     ||
        }                                                                                                            // | || [B.1] S4_PCE    ||
        if !IsValidTargetKind(t.Kind) {                                                                              // | || [B.1] S4_VK     ||
            return 0, fmt.Errorf("[SEC 4] invalid kind %q on %s", t.Kind, t.ID)                                      // | || [B.1] S4_VKF    ||
        }                                                                                                            // | || [B.1] S4_VKE    ||
        if t.Kind == KindGDoc && strings.TrimSpace(t.Title) == "" {                                                  // | || [B.1] S4_GT     ||
            return 0, fmt.Errorf("[SEC 4] missing gdoc title on %s", t.ID)                                           // | || [B.1] S4_GTF    ||
        }                                                                                                            // | || [B.1] S4_GTE    ||
        if strings.HasSuffix(t.LocalPath, "KNOWLEDGE_PACK_MANIFEST.json") {                                          // | || [B.1] S4_KM     ||
            hasManifestTarget = true                                                                                 // | || [B.1] S4_KMT    ||
        }                                                                                                            // | || [B.1] S4_KME    ||
        if !strings.HasPrefix(t.LocalPath, "omnicode/target/") {                                                     // | || [B.1] S4_TR     ||
            abs := filepath.Join(realRepoRoot, filepath.FromSlash(t.LocalPath))                                      // | || [B.1] S4_AP     ||
            if _, err := os.Stat(abs); err != nil {                                                                  // | || [B.1] S4_ST     ||
                return 0, fmt.Errorf(                                                                                // | || [B.1] S4_STFA   ||
                    "[SEC 4] tracked local_path missing for %s: %s", t.ID, t.LocalPath)                              // | || [B.1] S4_STF    ||
            }                                                                                                        // | || [B.1] S4_STE    ||
        }                                                                                                            // | || [B.1] S4_TRE    ||
    }                                                                                                                // | || [B.1] S4_LPE    ||
    if !hasManifestTarget {                                                                                          // | || [B.1] S4_HM2    ||
        return 0, fmt.Errorf("[SEC 4] KNOWLEDGE_PACK_MANIFEST.json missing from targets manifest")                   // | || [B.1] S4_HMF    ||
    }                                                                                                                // | || [B.1] S4_HM2E   ||
    batchesDir := filepath.Join(realRepoRoot, ".links", "batches")                                                   // | || [B.1] S4_BD     ||
    if bEntries, bErr := os.ReadDir(batchesDir); bErr == nil {                                                       // | || [B.1] S4_BR     ||
        for _, be := range bEntries {                                                                                // | || [B.1] S4_BL     ||
            if be.IsDir() || !strings.HasSuffix(be.Name(), ".txt") {                                                 // | || [B.1] S4_BF     ||
                continue                                                                                             // | || [B.1] S4_BC     ||
            }                                                                                                        // | || [B.1] S4_BFE    ||
            relBatch := ".links/batches/" + be.Name()                                                                // | || [B.1] S4_RB     ||
            if !seenLocalPaths[relBatch] {                                                                           // | || [B.1] S4_BM     ||
                return 0, fmt.Errorf("[SEC 4] .links batch missing from manifest: %s", relBatch)                     // | || [B.1] S4_BMF    ||
            }                                                                                                        // | || [B.1] S4_BME    ||
        }                                                                                                            // | || [B.1] S4_BLE    ||
    }                                                                                                                // | || [B.1] S4_BRE    ||
    return len(realM.Targets), nil                                                                                 // ==| || [B.1] S4_RET    ||
}                                                                                                                    // | || [B.1] FN_S4E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Sections 5..7 - Mobile Inbox/Outbox & Markdown LCS Diff Proofs | Z=0 SEC5_7 ]---------------+ || [B.2] SEC5_7    ||
// || | DOC: WHAT - Verifies inbox deduplication, outbox create/update idempotency, H2 parsing & >85% LCS savings.      | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures mobile relays never duplicate captures and diagram/math sanitization loses zero source.     | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Runs isolated TempDir fixtures and synthetic remote Doc AST slices completely offline.              | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: `selfTestSec5And6Mobile` & `selfTestSec7ParserAndLCS` ([MIN/REQ]) ]-------------------------------- | || [B.2.1] S57_FN  ||
// || | - - [ Group B.2.1.a: Offline Mobile Relay & Markdown LCS Compiler Proofs ] - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
// selfTestSec5And6Mobile verifies pull-inbox deduplication and push-outbox create/skip/update.                      // | || [B.2] DOC_S56A  ||
//   Parameters: tmpRoot - temp workspace; synthManifest - synthetic manifest with bridge_root.                      // | || [B.2] DOC_S56B  ||
//   Returns: nil on pass or Section 5/6 error.                                                                      // | || [B.2] DOC_S56C  ||
//   Invariants: Confined strictly to tmpRoot with mocked gdrive/gdocs runners.                                      // | || [B.2] DOC_S56D  ||
//   DAR: [E-LANG-0302 | Rollback] on inbox deduplication or outbox create/update drift.                             // | || [B.2] DOC_S56E  ||
func selfTestSec5And6Mobile(tmpRoot string, synthManifest BridgeManifest) error {                                    // | || [B.2] FN_S56    ||
    sweepTmp := filepath.Join(tmpRoot, "sweep_inbox")                                                                // | || [B.2] S5_SW     ||
    activeTmp := filepath.Join(tmpRoot, "active_scratch")                                                            // | || [B.2] S5_AC     ||
    if err := os.MkdirAll(sweepTmp, 0o755); err != nil {                                                             // | || [B.2] S5_M1     ||
        return err                                                                                                   // | || [B.2] S5_M1E    ||
    }                                                                                                                // | || [B.2] S5_M1F    ||
    if err := os.MkdirAll(activeTmp, 0o755); err != nil {                                                            // | || [B.2] S5_M2     ||
        return err                                                                                                   // | || [B.2] S5_M2E    ||
    }                                                                                                                // | || [B.2] S5_M2F    ||
    seedFiles := map[string]string{                                                                                  // | || [B.2] S5_SF     ||
        filepath.Join(sweepTmp, "INDEX.md"):                             "# Index\n",                                // | || [B.2] S5_SF1    ||
        filepath.Join(sweepTmp, "2026-12-17-capture-alpha-1a2b3c4d.md"): "# Alpha\n",                                // | || [B.2] S5_SF2    ||
        filepath.Join(sweepTmp, "2026-12-17-capture-beta-9z8y7x6w.md"):  "# Beta\n",                                 // | || [B.2] S5_SF3    ||
        filepath.Join(activeTmp, "2026-12-17_already_beta.md"):          "Source: 9z8y7x6w\n",                       // | || [B.2] S5_SF4    ||
    }                                                                                                                // | || [B.2] S5_SFE    ||
    for p, txt := range seedFiles {                                                                                  // | || [B.2] S5_WL     ||
        if err := os.WriteFile(p, []byte(txt), 0o644); err != nil {                                                  // | || [B.2] S5_WW     ||
            return err                                                                                               // | || [B.2] S5_WWE    ||
        }                                                                                                            // | || [B.2] S5_WWF    ||
    }                                                                                                                // | || [B.2] S5_WLE    ||
    var pullLog strings.Builder                                                                                      // | || [B.2] S5_LB     ||
    pst1, err := MirrorSweptInbox(sweepTmp, activeTmp, false, &pullLog)                                              // | || [B.2] S5_P1     ||
    if err != nil || pst1.SweptFiles != 2 || pst1.Mirrored != 1 || pst1.AlreadyStaged != 1 {                         // | || [B.2] S5_C1     ||
        return fmt.Errorf("[SEC 5] pull-inbox pass 1 mismatch: st=%+v err=%v", pst1, err)                            // | || [B.2] S5_F1     ||
    }                                                                                                                // | || [B.2] S5_C1E    ||
    pst2, err := MirrorSweptInbox(sweepTmp, activeTmp, false, &pullLog)                                              // | || [B.2] S5_P2     ||
    if err != nil || pst2.Mirrored != 0 || pst2.Unchanged != 1 || pst2.AlreadyStaged != 1 {                          // | || [B.2] S5_C2     ||
        return fmt.Errorf("[SEC 5] pull-inbox pass 2 mismatch: st=%+v err=%v", pst2, err)                            // | || [B.2] S5_F2     ||
    }                                                                                                                // | || [B.2] S5_C2E    ||
    outboxDir := filepath.Join(tmpRoot, "omnicode", "target", "companion_airlock")                                   // | || [B.2] S6_OD     ||
    if err := os.MkdirAll(outboxDir, 0o755); err != nil {                                                            // | || [B.2] S6_MK     ||
        return err                                                                                                   // | || [B.2] S6_MKE    ||
    }                                                                                                                // | || [B.2] S6_MKF    ||
    outboxSrc := filepath.Join(outboxDir, "PC_TO_PHONE_OUTBOX_LIVE.md")                                              // | || [B.2] S6_SP     ||
    if err := os.WriteFile(outboxSrc, []byte("# Outbox v1\n"), 0o644); err != nil {                                  // | || [B.2] S6_W1     ||
        return err                                                                                                   // | || [B.2] S6_W1E    ||
    }                                                                                                                // | || [B.2] S6_W1F    ||
    var outboxUploads, outboxUpdates, docCreates, docUpdates int                                                     // | || [B.2] S6_CT     ||
    var outboxGDocsSawQuota bool                                                                                     // | || [B.2] S6_GQ     ||
    outboxRunner := func(_ string, name string, args ...string) (string, error) {                                    // | || [B.2] S6_RN     ||
        joined := name + " " + strings.Join(args, " ")                                                               // | || [B.2] S6_JN     ||
        if name == "gdrive" && strings.Contains(joined, "readonly info") {                                           // | || [B.2] S6_R1     ||
            return "Name: BigHouse_Living_Bridge\n", nil                                                             // | || [B.2] S6_R1R    ||
        }                                                                                                            // | || [B.2] S6_R1E    ||
        if name == "gdocs" && strings.Contains(joined, "readonly info") {                                            // | || [B.2] S6_R2     ||
            return "Title: Pack 01\n", nil                                                                           // | || [B.2] S6_R2R    ||
        }                                                                                                            // | || [B.2] S6_R2E    ||
        if name == "gdrive" && strings.Contains(joined, "readonly ls") {                                             // | || [B.2] S6_LS     ||
            return `[]`, nil                                                                                         // | || [B.2] S6_LSR    ||
        }                                                                                                            // | || [B.2] S6_LSE    ||
        if name == "gdrive" && strings.Contains(joined, "mutate mkdir") {                                            // | || [B.2] S6_MK2    ||
            return "Created folder: Mobile_Outbox (ID: FLD_OUTBOX_12345)\n", nil                                     // | || [B.2] S6_MKR    ||
        }                                                                                                            // | || [B.2] S6_MK2E   ||
        if name == "gdrive" && strings.Contains(joined, "mutate upload") {                                           // | || [B.2] S6_UP     ||
            outboxUploads++                                                                                          // | || [B.2] S6_UPI    ||
            return "Uploaded file: 01_PC_to_Phone_Outbox_Live.md (ID: FILE_OUTBOX_12345)\n", nil                     // | || [B.2] S6_UPR    ||
        }                                                                                                            // | || [B.2] S6_UPE    ||
        if name == "gdrive" && strings.Contains(joined, "mutate update") {                                           // | || [B.2] S6_UD     ||
            outboxUpdates++                                                                                          // | || [B.2] S6_UDI    ||
            return `{"id":"FILE_OUTBOX_12345"}`, nil                                                                 // | || [B.2] S6_UDR    ||
        }                                                                                                            // | || [B.2] S6_UDE    ||
        if name == "gdocs" && strings.Contains(joined, "mutate import-md") {                                         // | || [B.2] S6_GD     ||
            if strings.Contains(joined, "--project="+synthManifest.GCPProjectID) {                                   // | || [B.2] S6_G1     ||
                outboxGDocsSawQuota = true                                                                           // | || [B.2] S6_G1T    ||
            }                                                                                                        // | || [B.2] S6_G1E    ||
            if strings.Contains(joined, "--update") {                                                                // | || [B.2] S6_G2     ||
                docUpdates++                                                                                         // | || [B.2] S6_G2I    ||
                return `{"documentId":"DOC_SIGNAL_12345"}`, nil                                                      // | || [B.2] S6_G2R    ||
            }                                                                                                        // | || [B.2] S6_G2E    ||
            docCreates++                                                                                             // | || [B.2] S6_G3I    ||
            return `{"documentId":"DOC_SIGNAL_12345"}`, nil                                                          // | || [B.2] S6_G3R    ||
        }                                                                                                            // | || [B.2] S6_GDE    ||
        return "", fmt.Errorf("unexpected outbox mock cmd: %s", joined)                                              // | || [B.2] S6_UX     ||
    }                                                                                                                // | || [B.2] S6_RNE    ||
    var outboxLog strings.Builder                                                                                    // | || [B.2] S6_LB     ||
    obEng := &SyncEngine{                                                                                            // | || [B.2] S6_EG     ||
        RepoRoot: tmpRoot, Manifest: synthManifest,                                                                  // | || [B.2] S6_E1     ||
        WALPath:  filepath.Join(tmpRoot, "target", "wal.json"),                                                      // | || [B.2] S6_E1B    ||
        Runner:   outboxRunner, SleepFn: func(_ time.Duration) {},                                                   // | || [B.2] S6_E2     ||
        Backoffs: []time.Duration{time.Millisecond},                                                                 // | || [B.2] S6_E2B    ||
        MaxRetries: 2, Out: &outboxLog, ErrOut: &outboxLog,                                                          // | || [B.2] S6_E3     ||
    }                                                                                                                // | || [B.2] S6_EGE    ||
    if _, err := obEng.RunPushOutbox(false, false, synthManifest.GCPProjectID); err != nil ||                        // | || [B.2] S6_P1A    ||
        outboxUploads != 1 || outboxUpdates != 0 || docCreates != 1 ||                                               // | || [B.2] S6_P1B    ||
        docUpdates != 0 || !outboxGDocsSawQuota {                                                                    // | || [B.2] S6_P1B2   ||
        return fmt.Errorf("[SEC 6] push-outbox create mismatch: err=%v", err)                                        // | || [B.2] S6_P1F    ||
    }                                                                                                                // | || [B.2] S6_P1E    ||
    if _, err := obEng.RunPushOutbox(false, false, synthManifest.GCPProjectID); err != nil ||                        // | || [B.2] S6_P2A    ||
        outboxUploads != 1 || outboxUpdates != 0 || docCreates != 1 || docUpdates != 0 {                             // | || [B.2] S6_P2B    ||
        return fmt.Errorf("[SEC 6] push-outbox idempotency mismatch: err=%v", err)                                   // | || [B.2] S6_P2F    ||
    }                                                                                                                // | || [B.2] S6_P2E    ||
    if err := os.WriteFile(outboxSrc, []byte("# Outbox v2\n"), 0o644); err != nil {                                  // | || [B.2] S6_W2     ||
        return err                                                                                                   // | || [B.2] S6_W2E    ||
    }                                                                                                                // | || [B.2] S6_W2F    ||
    if _, err := obEng.RunPushOutbox(false, false, synthManifest.GCPProjectID); err != nil ||                        // | || [B.2] S6_P3A    ||
        outboxUploads != 1 || outboxUpdates != 1 || docCreates != 1 || docUpdates != 1 {                             // | || [B.2] S6_P3B    ||
        return fmt.Errorf("[SEC 6] push-outbox update mismatch: err=%v", err)                                        // | || [B.2] S6_P3F    ||
    }                                                                                                                // | || [B.2] S6_P3E    ||
    return nil                                                                                                     // ==| || [B.2] S56_RET   ||
}                                                                                                                    // | || [B.2] FN_S56E   ||
// selfTestSec7ParserAndLCS verifies H2 parsing, DP LCS descending spans, >85% savings & sanitizer.                  // | || [B.2] DOC_S7A   ||
//   Parameters: none.                                                                                               // | || [B.2] DOC_S7B   ||
//   Returns: kpSampleV1, kpSampleV2, synthRemote AST for Section 8 reuse, and nil error on pass.                    // | || [B.2] DOC_S7C   ||
//   Invariants: Zero disk or network I/O.                                                                           // | || [B.2] DOC_S7D   ||
//   DAR: [E-LANG-0302 | Rollback] on heading parse, LCS order, savings, or fence sanitizer drift.                   // | || [B.2] DOC_S7E   ||
func selfTestSec7ParserAndLCS() (string, string, []GDocStructureEl, error) {                                         // | || [B.2] FN_S7     ||
    bigBody := strings.Repeat(                                                                                       // | || [B.2] S7_BB     ||
        "Verified sovereign systems line for incremental section testing.\n", 80)                                    // | || [B.2] S7_BB2    ||
    kpSampleV1 := strings.Join([]string{                                                                             // | || [B.2] S7_V1     ||
        "# OmniCode Knowledge Packet: Test Plans", "", "- **Category:** `plans_and_offshoots`",                      // | || [B.2] S7_1      ||
        "- **Coordinate:** `v0.2.0-dev`", "", "---", "", "<!--",                                                     // | || [B.2] S7_2      ||
        "## Source: `should_be_ignored_inside_html_comment.md`", "-->", "",                                          // | || [B.2] S7_3      ||
        "## Source: `agents/plans/alpha_plan.md`", "", "```markdown",                                                // | || [B.2] S7_4      ||
        "## Source: `fake_heading_inside_code_fence.md`", "```", "", bigBody, "---", "",                             // | || [B.2] S7_5      ||
        "## Source: `agents/plans/beta_plan.md`", "", "Beta original line.", "", "---", "",                          // | || [B.2] S7_6      ||
        "## Source: `agents/plans/gamma_plan.md`", "", bigBody, "---", "",                                           // | || [B.2] S7_7      ||
        "## Source: `agents/plans/delta_plan.md`", "", bigBody, "---", "",                                           // | || [B.2] S7_8      ||
    }, "\n")                                                                                                         // | || [B.2] S7_V1E    ||
    pV1 := ParseMarkdownSections(kpSampleV1)                                                                         // | || [B.2] S7_P1     ||
    if !pV1.IsKnowledgePack || !pV1.Sectionable || len(pV1.Sections) != 4 {                                          // | || [B.2] S7_C1     ||
        return "", "", nil, fmt.Errorf("[SEC 7] KP parse mismatch: len=%d", len(pV1.Sections))                       // | || [B.2] S7_F1     ||
    }                                                                                                                // | || [B.2] S7_C1E    ||
    if pV1.Sections[0].Key != "Source: agents/plans/alpha_plan.md" ||                                                // | || [B.2] S7_C2A    ||
        pV1.Sections[3].Key != "Source: agents/plans/delta_plan.md" {                                                // | || [B.2] S7_C2B    ||
        return "", "", nil, fmt.Errorf(                                                                              // | || [B.2] S7_F2A    ||
            "[SEC 7] heading normalization failed: %q", pV1.Sections[0].Key)                                         // | || [B.2] S7_F2     ||
    }                                                                                                                // | || [B.2] S7_C2E    ||
    gotNH := NormalizeHeadingKey("5. **Polarity**, [T4 Lattice](x.md) and `(1:NULL)` _Singularity_")                 // | || [B.2] S7_NH     ||
    if gotNH != "5. Polarity, T4 Lattice and (1:NULL) Singularity" {                                                 // | || [B.2] S7_NHC    ||
        return "", "", nil, fmt.Errorf("[SEC 7] NormalizeHeadingKey=%q", gotNH)                                      // | || [B.2] S7_NHF    ||
    }                                                                                                                // | || [B.2] S7_NHE    ||
    kpSampleV2 := strings.Replace(                                                                                   // | || [B.2] S7_V2A    ||
        kpSampleV1, "Beta original line.", "Beta updated incrementally!", 1) +                                       // | || [B.2] S7_V2A2   ||
        "## Source: `agents/plans/epsilon_plan.md`\n\nAppended tail section.\n\n---\n"                               // | || [B.2] S7_V2B    ||
    pV2 := ParseMarkdownSections(kpSampleV2)                                                                         // | || [B.2] S7_P2     ||
    if len(pV2.Sections) != 5 {                                                                                      // | || [B.2] S7_C3     ||
        return "", "", nil, fmt.Errorf(                                                                              // | || [B.2] S7_F3A    ||
            "[SEC 7] KP v2 expected 5 sections, got %d", len(pV2.Sections))                                          // | || [B.2] S7_F3     ||
    }                                                                                                                // | || [B.2] S7_C3E    ||
    synthRemote := []GDocStructureEl{                                                                                // | || [B.2] S7_RM     ||
        {Index: 1, Type: "HEADING", Level: 1, Text: "OmniCode Knowledge Packet: Test Plans",                         // | || [B.2] S7_R1A    ||
            StartIndex: 1, EndIndex: 40},                                                                            // | || [B.2] S7_R1B    ||
        {Index: 2, Type: "HEADING", Level: 2, Text: "Source: agents/plans/alpha_plan.md",                            // | || [B.2] S7_R2A    ||
            StartIndex: 100, EndIndex: 140},                                                                         // | || [B.2] S7_R2B    ||
        {Index: 3, Type: "HEADING", Level: 2, Text: "Source: agents/plans/beta_plan.md",                             // | || [B.2] S7_R3A    ||
            StartIndex: 5200, EndIndex: 5240},                                                                       // | || [B.2] S7_R3B    ||
        {Index: 4, Type: "HEADING", Level: 2, Text: "Source: agents/plans/gamma_plan.md",                            // | || [B.2] S7_R4A    ||
            StartIndex: 5400, EndIndex: 5440},                                                                       // | || [B.2] S7_R4B    ||
        {Index: 5, Type: "HEADING", Level: 2, Text: "Source: agents/plans/delta_plan.md",                            // | || [B.2] S7_R5A    ||
            StartIndex: 10500, EndIndex: 10540},                                                                     // | || [B.2] S7_R5B    ||
        {Index: 6, Type: "HORIZONTAL_RULE", Text: "---", StartIndex: 15600, EndIndex: 15602},                        // | || [B.2] S7_R6     ||
    }                                                                                                                // | || [B.2] S7_RME    ||
    rAnchors, docEnd := ExtractRemoteSectionAnchors(synthRemote, true)                                               // | || [B.2] S7_AN     ||
    spans, sentBytes, chSecs, ok := BuildSectionDiffSpans(                                                           // | || [B.2] S7_DF1    ||
        ToWALSections(pV1.Sections), pV2.Sections, rAnchors, docEnd)                                                 // | || [B.2] S7_DF2    ||
    if !ok || len(spans) != 2 || chSecs != 2 {                                                                       // | || [B.2] S7_C4     ||
        return "", "", nil, fmt.Errorf("[SEC 7] diff spans mismatch: ok=%v len=%d", ok, len(spans))                  // | || [B.2] S7_F4     ||
    }                                                                                                                // | || [B.2] S7_C4E    ||
    if spans[0].InsertAt <= spans[1].InsertAt ||                                                                     // | || [B.2] S7_C5     ||
        spans[0].InsertAt != 15601 || spans[1].InsertAt != 5200 {                                                    // | || [B.2] S7_C5B    ||
        return "", "", nil, fmt.Errorf("[SEC 7] bottom-up ordering failed: %+v", spans)                              // | || [B.2] S7_F5     ||
    }                                                                                                                // | || [B.2] S7_C5E    ||
    if sentBytes*6 >= int64(len(kpSampleV2)) {                                                                       // | || [B.2] S7_C6     ||
        return "", "", nil, fmt.Errorf(                                                                              // | || [B.2] S7_F6A    ||
            "[SEC 7] expected >85%% savings, sent=%d/%d", sentBytes, len(kpSampleV2))                                // | || [B.2] S7_F6     ||
    }                                                                                                                // | || [B.2] S7_C6E    ||
    ops := CompileSectionBatchOps(spans)                                                                             // | || [B.2] S7_OP     ||
    if len(ops) != 3 || ops[0].Op != "markdown" ||                                                                   // | || [B.2] S7_C7     ||
        ops[1].Op != "delete-range" || ops[2].Op != "markdown" {                                                     // | || [B.2] S7_C7B    ||
        return "", "", nil, fmt.Errorf("[SEC 7] compiled ops mismatch: %+v", ops)                                    // | || [B.2] S7_F7     ||
    }                                                                                                                // | || [B.2] S7_C7E    ||
    dirtyMD := strings.Join([]string{                                                                                // | || [B.2] S7_DM     ||
        "<!--", "BLOCK 1: METADATA BLOCK", "-->", "## Source: `agents/plans/example.md`", "",                        // | || [B.2] S7_D1     ||
        "```mermaid", "flowchart LR", "    A --> B", "```", "",                                                      // | || [B.2] S7_D2     ||
        "```dot", "digraph G { A -> B; }", "```", "",                                                                // | || [B.2] S7_D3     ||
        "```graphviz", "graph H { X -- Y; }", "```", "",                                                             // | || [B.2] S7_D3B    ||
        "```sequence-diagram", "Alice->Bob: Hi", "```", "", "$$", "E = mc^2", "$$", "",                              // | || [B.2] S7_D4     ||
        "~~~~markdown", "```mermaid", "nested_example_stays_untouched", "```", "~~~~", "",                           // | || [B.2] S7_D5     ||
    }, "\n")                                                                                                         // | || [B.2] S7_DME    ||
    san := SanitizeMarkdownForGDocsBatch(dirtyMD)                                                                    // | || [B.2] S7_SN     ||
    if strings.Contains(san, "BLOCK 1: METADATA BLOCK") || strings.Contains(san, "<!--") {                           // | || [B.2] S7_S1     ||
        return "", "", nil, fmt.Errorf("[SEC 7] HTML comment leaked into batch markdown")                            // | || [B.2] S7_S1F    ||
    }                                                                                                                // | || [B.2] S7_S1E    ||
    if strings.Contains(san, "```dot\n") || strings.Contains(san, "```graphviz\n") ||                                // | || [B.2] S7_S2A    ||
        strings.Contains(san, "```sequence-diagram\n") {                                                             // | || [B.2] S7_S2B    ||
        return "", "", nil, fmt.Errorf("[SEC 7] diagram fence tag not neutralized")                                  // | || [B.2] S7_S2F    ||
    }                                                                                                                // | || [B.2] S7_S2E    ||
    if !strings.Contains(san, "flowchart LR\n    A --> B\n") ||                                                      // | || [B.2] S7_S3     ||
        !strings.Contains(san, "```text\nE = mc^2\n```") {                                                           // | || [B.2] S7_S3B    ||
        return "", "", nil, fmt.Errorf("[SEC 7] diagram/math source lost during sanitization")                       // | || [B.2] S7_S3F    ||
    }                                                                                                                // | || [B.2] S7_S3E    ||
    nestedWant := "~~~~markdown\n```mermaid\nnested_example_stays_untouched\n```\n~~~~"                              // | || [B.2] S7_S4A    ||
    if !strings.Contains(san, nestedWant) {                                                                          // | || [B.2] S7_S4     ||
        return "", "", nil, fmt.Errorf("[SEC 7] outer nested markdown fence was altered")                            // | || [B.2] S7_S4F    ||
    }                                                                                                                // | || [B.2] S7_S4E    ||
    return kpSampleV1, kpSampleV2, synthRemote, nil                                                                // ==| || [B.2] S7_RET    ||
}                                                                                                                    // | || [B.2] FN_S7E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Sections 8..9 (Delta Auto-Heal, PGID Kill, 32KiB Cap, SJF) & `RunSelfTest` | Z=0 SEC8_9 ]-----+ || [B.3] SEC8_9    ||
// || | DOC: WHAT - Runs delta-batch + mismatch auto-heal, PGID kill (`<1s`), >32KiB cap, QuotaCache, SJF & main entry. | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Certifies all 9 bridge resilience laws end-to-end before any live Drive sync runs.                  | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Orchestrates Sections 1..9 inside `os.MkdirTemp` and prints `PASS 9/9` on full closure.             | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: `selfTestSec8DeltaAutoHeal`, `selfTestSec9HangupAndCache` & `RunSelfTest` ([STD]) ]---------------- | || [B.3.1] S89_FN  ||
// || | - - [ Group B.3.1.a: Auto-Heal, PGID Watchdog, 32KiB Cap, QuotaCache & Master Harness ] - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
// selfTestSec8DeltaAutoHeal verifies lossless import -> delta_batch -> external drift auto-heal.                    // | || [B.3] DOC_S8A   ||
//   Parameters: tmpRoot - temp dir; kpV1/kpV2 - fixtures; synthRemote - baseline remote Doc AST.                    // | || [B.3] DOC_S8B   ||
//   Returns: nil on pass or Section 8 error.                                                                        // | || [B.3] DOC_S8C   ||
//   Invariants: Zero live API calls; tests `--auto-fit-tables=false` and fallback import-md.                        // | || [B.3] DOC_S8D   ||
//   DAR: [E-LANG-0302 | Rollback] on delta batch or self-heal fallback regression.                                  // | || [B.3] DOC_S8E   ||
func selfTestSec8DeltaAutoHeal(                                                                                      // | || [B.3] FN_S80    ||
    tmpRoot string, kpV1 string, kpV2 string, synthRemote []GDocStructureEl,                                         // | || [B.3] FN_S81    ||
) error {                                                                                                            // | || [B.3] FN_S8     ||
    deltaDocPath := filepath.Join(tmpRoot, "pack", "delta_kp.md")                                                    // | || [B.3] S8_DP     ||
    if err := os.WriteFile(deltaDocPath, []byte(kpV1), 0o644); err != nil {                                          // | || [B.3] S8_W1     ||
        return err                                                                                                   // | || [B.3] S8_W1E    ||
    }                                                                                                                // | || [B.3] S8_W1F    ||
    deltaManifest := BridgeManifest{                                                                                 // | || [B.3] S8_MN     ||
        GCPProjectID: "gen-lang-client-0301097218", WALRelPath: "target/delta_wal.json",                             // | || [B.3] S8_M1     ||
        Folders: map[string]string{"bridge_root": "ROOT_FAKE"},                                                      // | || [B.3] S8_M2     ||
        Targets: []BridgeTarget{                                                                                     // | || [B.3] S8_M3     ||
            {ID: "kp_delta", Group: "knowledge_docs", Kind: KindGDoc,                                                // | || [B.3] S8_T1A    ||
                LocalPath: "pack/delta_kp.md", DriveID: "DOC_DELTA", Title: "Delta KP"},                             // | || [B.3] S8_T1B    ||
        },                                                                                                           // | || [B.3] S8_M3E    ||
    }                                                                                                                // | || [B.3] S8_MNE    ||
    remoteLiveEls := synthRemote                                                                                     // | || [B.3] S8_RL     ||
    var deltaBatchCalls, deltaFullImportCalls int                                                                    // | || [B.3] S8_CT     ||
    var sawLosslessFlags, sawNoAutoFitBatch bool                                                                     // | || [B.3] S8_FG     ||
    deltaRunner := func(_ string, name string, args ...string) (string, error) {                                     // | || [B.3] S8_RN     ||
        joined := name + " " + strings.Join(args, " ")                                                               // | || [B.3] S8_JN     ||
        if name == "gdrive" && strings.Contains(joined, "readonly info") {                                           // | || [B.3] S8_R1     ||
            return "Name: BigHouse_Living_Bridge\n", nil                                                             // | || [B.3] S8_R1R    ||
        }                                                                                                            // | || [B.3] S8_R1E    ||
        if name == "gdocs" && strings.Contains(joined, "readonly info") {                                            // | || [B.3] S8_R2     ||
            return "Title: Delta KP\n", nil                                                                          // | || [B.3] S8_R2R    ||
        }                                                                                                            // | || [B.3] S8_R2E    ||
        if name == "gdocs" && strings.Contains(joined, "readonly structure") {                                       // | || [B.3] S8_RS     ||
            rawJSON, _ := json.Marshal(remoteLiveEls)                                                                // | || [B.3] S8_RJ     ||
            return string(rawJSON), nil                                                                              // | || [B.3] S8_RSR    ||
        }                                                                                                            // | || [B.3] S8_RSE    ||
        if name == "gdocs" && strings.Contains(joined, "mutate batch") {                                             // | || [B.3] S8_MB     ||
            deltaBatchCalls++                                                                                        // | || [B.3] S8_MBI    ||
            if strings.Contains(joined, "--auto-fit-tables=false") {                                                 // | || [B.3] S8_AF     ||
                sawNoAutoFitBatch = true                                                                             // | || [B.3] S8_AFT    ||
            }                                                                                                        // | || [B.3] S8_AFE    ||
            remoteLiveEls = append(append([]GDocStructureEl{}, synthRemote[:5]...),                                  // | || [B.3] S8_RU1    ||
                GDocStructureEl{Index: 6, Type: "HEADING", Level: 2,                                                 // | || [B.3] S8_RU2    ||
                    Text: "Source: agents/plans/epsilon_plan.md",                                                    // | || [B.3] S8_RU3    ||
                    StartIndex: 15602, EndIndex: 15645},                                                             // | || [B.3] S8_RU3B   ||
                GDocStructureEl{Index: 7, Type: "HORIZONTAL_RULE",                                                   // | || [B.3] S8_RU4A   ||
                    Text: "---", StartIndex: 15700, EndIndex: 15702},                                                // | || [B.3] S8_RU4    ||
            )                                                                                                        // | || [B.3] S8_RUE    ||
            return "Batch executed ok", nil                                                                          // | || [B.3] S8_MBR    ||
        }                                                                                                            // | || [B.3] S8_MBE    ||
        if name == "gdocs" && strings.Contains(joined, "mutate import-md") {                                         // | || [B.3] S8_IM     ||
            deltaFullImportCalls++                                                                                   // | || [B.3] S8_IMI    ||
            if strings.Contains(joined, "--render-diagrams=false") &&                                                // | || [B.3] S8_L1     ||
                strings.Contains(joined, "--render-math=false") &&                                                   // | || [B.3] S8_L2     ||
                strings.Contains(joined, "--auto-fit-tables=false") &&                                               // | || [B.3] S8_L3     ||
                strings.Contains(joined, "--polish-layout=false") {                                                  // | || [B.3] S8_L4     ||
                sawLosslessFlags = true                                                                              // | || [B.3] S8_LT     ||
            }                                                                                                        // | || [B.3] S8_LE     ||
            return "imported ok", nil                                                                                // | || [B.3] S8_IMR    ||
        }                                                                                                            // | || [B.3] S8_IME    ||
        return "", fmt.Errorf("unexpected delta mock cmd: %s", joined)                                               // | || [B.3] S8_UX     ||
    }                                                                                                                // | || [B.3] S8_RNE    ||
    var deltaLog strings.Builder                                                                                     // | || [B.3] S8_LB     ||
    deltaEng := &SyncEngine{                                                                                         // | || [B.3] S8_EG     ||
        RepoRoot: tmpRoot, Manifest: deltaManifest,                                                                  // | || [B.3] S8_E1     ||
        WALPath:  filepath.Join(tmpRoot, "target", "delta_wal.json"),                                                // | || [B.3] S8_E1B    ||
        Runner:   deltaRunner, SleepFn: func(_ time.Duration) {},                                                    // | || [B.3] S8_E2     ||
        Backoffs: []time.Duration{time.Millisecond},                                                                 // | || [B.3] S8_E2B    ||
        MaxRetries: 2, Out: &deltaLog, ErrOut: &deltaLog,                                                            // | || [B.3] S8_E3     ||
    }                                                                                                                // | || [B.3] S8_EGE    ||
    st8a, err := deltaEng.RunSync("all", false, true, false, false, deltaManifest.GCPProjectID)                      // | || [B.3] S8_P1     ||
    if err != nil || st8a.FullImported != 1 || !sawLosslessFlags {                                                   // | || [B.3] S8_C1     ||
        return fmt.Errorf("[SEC 8] initial fast import failed: st=%+v err=%v", st8a, err)                            // | || [B.3] S8_F1     ||
    }                                                                                                                // | || [B.3] S8_C1E    ||
    if err := os.WriteFile(deltaDocPath, []byte(kpV2), 0o644); err != nil {                                          // | || [B.3] S8_W2     ||
        return err                                                                                                   // | || [B.3] S8_W2E    ||
    }                                                                                                                // | || [B.3] S8_W2F    ||
    st8b, err := deltaEng.RunSync("all", false, true, false, false, deltaManifest.GCPProjectID)                      // | || [B.3] S8_P2     ||
    if err != nil || st8b.DeltaPatched != 1 || deltaBatchCalls != 1 ||                                               // | || [B.3] S8_C2A    ||
        deltaFullImportCalls != 1 || !sawNoAutoFitBatch {                                                            // | || [B.3] S8_C2B    ||
        return fmt.Errorf("[SEC 8] delta_batch pass failed: st=%+v err=%v", st8b, err)                               // | || [B.3] S8_F2     ||
    }                                                                                                                // | || [B.3] S8_C2E    ||
    remoteLiveEls = []GDocStructureEl{                                                                               // | || [B.3] S8_DR     ||
        {Index: 1, Type: "HEADING", Level: 2, Text: "Source: manually_renamed_outside_bridge.md",                    // | || [B.3] S8_D1A    ||
            StartIndex: 100, EndIndex: 150},                                                                         // | || [B.3] S8_D1B    ||
        {Index: 2, Type: "HORIZONTAL_RULE", Text: "---", StartIndex: 200, EndIndex: 202},                            // | || [B.3] S8_D2     ||
    }                                                                                                                // | || [B.3] S8_DRE    ||
    kpV3 := strings.Replace(kpV2, "Beta updated incrementally!", "Beta v3 after external drift", 1)                  // | || [B.3] S8_V3     ||
    if err := os.WriteFile(deltaDocPath, []byte(kpV3), 0o644); err != nil {                                          // | || [B.3] S8_W3     ||
        return err                                                                                                   // | || [B.3] S8_W3E    ||
    }                                                                                                                // | || [B.3] S8_W3F    ||
    st8c, err := deltaEng.RunSync("all", false, true, false, false, deltaManifest.GCPProjectID)                      // | || [B.3] S8_P3     ||
    if err != nil || st8c.FullImported != 1 || deltaFullImportCalls != 2 {                                           // | || [B.3] S8_C3     ||
        return fmt.Errorf("[SEC 8] mismatch auto-heal failed: st=%+v full=%d err=%v",                                // | || [B.3] S8_F3A    ||
            st8c, deltaFullImportCalls, err)                                                                         // | || [B.3] S8_F3B    ||
    }                                                                                                                // | || [B.3] S8_C3E    ||
    return nil                                                                                                     // ==| || [B.3] S8_RET    ||
}                                                                                                                    // | || [B.3] FN_S8E    ||
// selfTestSec9HangupAndCache verifies PGID kill, >32KiB delta cap, WAL QuotaCache TTL & SJF order.                  // | || [B.3] DOC_S9A   ||
//   Parameters: tmpRoot - isolated temporary directory for Section 9 fixtures.                                      // | || [B.3] DOC_S9B   ||
//   Returns: nil on pass or Section 9 error.                                                                        // | || [B.3] DOC_S9C   ||
//   Invariants: Runs 150ms PGID timeout on `sh -c "sleep 30"` verifying <2s SIGKILL teardown.                       // | || [B.3] DOC_S9D   ||
//   DAR: [E-LANG-0302 | Rollback] on PGID leak, 32KiB cap bypass, cache miss, or SJF inversion.                     // | || [B.3] DOC_S9E   ||
func selfTestSec9HangupAndCache(tmpRoot string) error {                                                              // | || [B.3] FN_S9     ||
    pgidStart := time.Now()                                                                                          // | || [B.3] S9_ST     ||
    boundedRunner := NewBoundedCmdRunner(150 * time.Millisecond)                                                     // | || [B.3] S9_BR     ||
    _, timeoutErr := boundedRunner(tmpRoot, "sh", "-c", "sleep 30")                                                  // | || [B.3] S9_RN     ||
    pgidElapsed := time.Since(pgidStart)                                                                             // | || [B.3] S9_EL     ||
    if !errors.Is(timeoutErr, context.DeadlineExceeded) || pgidElapsed > 2*time.Second {                             // | || [B.3] S9_CK     ||
        return fmt.Errorf(                                                                                           // | || [B.3] S9_CFA    ||
            "[SEC 9A] bounded PGID timeout failed: err=%v elapsed=%s", timeoutErr, pgidElapsed)                      // | || [B.3] S9_CF     ||
    }                                                                                                                // | || [B.3] S9_CKE    ||
    largePad := strings.Repeat(                                                                                      // | || [B.3] S9_LP     ||
        "Sovereign bedrock architectural invariant telemetry record line.\n", 650)                                   // | || [B.3] S9_LP2    ||
    hugeDocV1 := strings.Join([]string{                                                                              // | || [B.3] S9_HV     ||
        "# OmniCode Knowledge Packet: Huge Test", "", "- **Category:** `plans_and_offshoots`",                       // | || [B.3] S9_H1     ||
        "- **Coordinate:** `v0.2.0-dev`", "", "---", "",                                                             // | || [B.3] S9_H2     ||
        "## Source: `agents/plans/sec_a.md`", "", largePad,                                                          // | || [B.3] S9_H2B    ||
        "---", "", "## Source: `agents/plans/sec_b.md`", "", "Small initial B.", "", "---", "",                      // | || [B.3] S9_H3     ||
        "## Source: `agents/plans/sec_c.md`", "", largePad, "---", "",                                               // | || [B.3] S9_H4     ||
        "## Source: `agents/plans/sec_d.md`", "", largePad, "---", "",                                               // | || [B.3] S9_H5     ||
    }, "\n")                                                                                                         // | || [B.3] S9_HVE    ||
    hugeDocV2 := strings.Replace(hugeDocV1, "Small initial B.", largePad, 1)                                         // | || [B.3] S9_HV2    ||
    hugeDocPath := filepath.Join(tmpRoot, "pack", "huge_delta.md")                                                   // | || [B.3] S9_HP     ||
    if err := os.WriteFile(hugeDocPath, []byte(hugeDocV1), 0o644); err != nil {                                      // | || [B.3] S9_W1     ||
        return err                                                                                                   // | || [B.3] S9_W1E    ||
    }                                                                                                                // | || [B.3] S9_W1F    ||
    hugeRemote := []GDocStructureEl{                                                                                 // | || [B.3] S9_HR     ||
        {Index: 1, Type: "HEADING", Level: 1, Text: "OmniCode Knowledge Packet: Huge Test",                          // | || [B.3] S9_R1A    ||
            StartIndex: 1, EndIndex: 40},                                                                            // | || [B.3] S9_R1B    ||
        {Index: 2, Type: "HEADING", Level: 2, Text: "Source: agents/plans/sec_a.md",                                 // | || [B.3] S9_R2A    ||
            StartIndex: 100, EndIndex: 135},                                                                         // | || [B.3] S9_R2B    ||
        {Index: 3, Type: "HEADING", Level: 2, Text: "Source: agents/plans/sec_b.md",                                 // | || [B.3] S9_R3A    ||
            StartIndex: 42000, EndIndex: 42035},                                                                     // | || [B.3] S9_R3B    ||
        {Index: 4, Type: "HEADING", Level: 2, Text: "Source: agents/plans/sec_c.md",                                 // | || [B.3] S9_R4A    ||
            StartIndex: 42100, EndIndex: 42135},                                                                     // | || [B.3] S9_R4B    ||
        {Index: 5, Type: "HEADING", Level: 2, Text: "Source: agents/plans/sec_d.md",                                 // | || [B.3] S9_R5A    ||
            StartIndex: 84000, EndIndex: 84035},                                                                     // | || [B.3] S9_R5B    ||
        {Index: 6, Type: "HORIZONTAL_RULE", Text: "---", StartIndex: 126000, EndIndex: 126002},                      // | || [B.3] S9_R6     ||
    }                                                                                                                // | || [B.3] S9_HRE    ||
    var sec9BatchCalls, sec9ImportCalls, sec9ReadonlyInfoCalls int                                                   // | || [B.3] S9_CT     ||
    var sec9UploadOrder []string                                                                                     // | || [B.3] S9_OR     ||
    if err := os.WriteFile(                                                                                          // | || [B.3] S9_W2A    ||
        filepath.Join(tmpRoot, "pack", "sjf_small.txt"), []byte("small-10B\n"), 0o644);                              // | || [B.3] S9_W2A2   ||
        err != nil {                                                                                                 // | || [B.3] S9_W2B    ||
        return err                                                                                                   // | || [B.3] S9_W2E    ||
    }                                                                                                                // | || [B.3] S9_W2F    ||
    if err := os.WriteFile(filepath.Join(tmpRoot, "pack", "sjf_large.txt"),                                          // | || [B.3] S9_W3A    ||
        []byte(strings.Repeat("large-payload-line\n", 30)), 0o644); err != nil {                                     // | || [B.3] S9_W3B    ||
        return err                                                                                                   // | || [B.3] S9_W3E    ||
    }                                                                                                                // | || [B.3] S9_W3F    ||
    sec9Manifest := BridgeManifest{                                                                                  // | || [B.3] S9_MN     ||
        GCPProjectID: "gen-lang-client-0301097218", WALRelPath: "target/sec9_wal.json",                              // | || [B.3] S9_M1     ||
        Folders: map[string]string{"bridge_root": "ROOT_FAKE"},                                                      // | || [B.3] S9_M2     ||
        Targets: []BridgeTarget{                                                                                     // | || [B.3] S9_M3     ||
            {ID: "large_first_in_manifest", Group: "knowledge_raw", Kind: KindGDriveRaw,                             // | || [B.3] S9_T1A    ||
                LocalPath: "pack/sjf_large.txt", DriveID: "RAW_LARGE"},                                              // | || [B.3] S9_T1B    ||
            {ID: "small_second_in_manifest", Group: "knowledge_raw", Kind: KindGDriveRaw,                            // | || [B.3] S9_T2A    ||
                LocalPath: "pack/sjf_small.txt", DriveID: "RAW_SMALL"},                                              // | || [B.3] S9_T2B    ||
            {ID: "huge_doc", Group: "knowledge_docs", Kind: KindGDoc,                                                // | || [B.3] S9_T3A    ||
                LocalPath: "pack/huge_delta.md", DriveID: "DOC_HUGE", Title: "Huge KP"},                             // | || [B.3] S9_T3B    ||
        },                                                                                                           // | || [B.3] S9_M3E    ||
    }                                                                                                                // | || [B.3] S9_MNE    ||
    sec9Runner := func(_ string, name string, args ...string) (string, error) {                                      // | || [B.3] S9_RN2    ||
        joined := name + " " + strings.Join(args, " ")                                                               // | || [B.3] S9_JN     ||
        if strings.Contains(joined, "readonly info") {                                                               // | || [B.3] S9_RO     ||
            sec9ReadonlyInfoCalls++                                                                                  // | || [B.3] S9_ROI    ||
            return "OK\n", nil                                                                                       // | || [B.3] S9_ROR    ||
        }                                                                                                            // | || [B.3] S9_ROE    ||
        if name == "gdocs" && strings.Contains(joined, "readonly structure") {                                       // | || [B.3] S9_RS     ||
            rawJSON, _ := json.Marshal(hugeRemote)                                                                   // | || [B.3] S9_RJ     ||
            return string(rawJSON), nil                                                                              // | || [B.3] S9_RSR    ||
        }                                                                                                            // | || [B.3] S9_RSE    ||
        if name == "gdocs" && strings.Contains(joined, "mutate batch") {                                             // | || [B.3] S9_MB     ||
            sec9BatchCalls++                                                                                         // | || [B.3] S9_MBI    ||
            return "Batch ok", nil                                                                                   // | || [B.3] S9_MBR    ||
        }                                                                                                            // | || [B.3] S9_MBE    ||
        if name == "gdocs" && strings.Contains(joined, "mutate import-md") {                                         // | || [B.3] S9_IM     ||
            sec9ImportCalls++                                                                                        // | || [B.3] S9_IMI    ||
            sec9UploadOrder = append(sec9UploadOrder, "DOC_HUGE")                                                    // | || [B.3] S9_IMO    ||
            return "imported ok", nil                                                                                // | || [B.3] S9_IMR    ||
        }                                                                                                            // | || [B.3] S9_IME    ||
        if name == "gdrive" && strings.Contains(joined, "mutate update") && len(args) >= 3 {                         // | || [B.3] S9_UD     ||
            sec9UploadOrder = append(sec9UploadOrder, args[2])                                                       // | || [B.3] S9_UDO    ||
            return "updated ok", nil                                                                                 // | || [B.3] S9_UDR    ||
        }                                                                                                            // | || [B.3] S9_UDE    ||
        return "", fmt.Errorf("unexpected sec9 mock cmd: %s", joined)                                                // | || [B.3] S9_UX     ||
    }                                                                                                                // | || [B.3] S9_RN2E   ||
    var sec9Log strings.Builder                                                                                      // | || [B.3] S9_LB     ||
    sec9Eng := &SyncEngine{                                                                                          // | || [B.3] S9_EG     ||
        RepoRoot: tmpRoot, Manifest: sec9Manifest,                                                                   // | || [B.3] S9_E1     ||
        WALPath:  filepath.Join(tmpRoot, "target", "sec9_wal.json"),                                                 // | || [B.3] S9_E1B    ||
        Runner:   sec9Runner, SleepFn: func(_ time.Duration) {},                                                     // | || [B.3] S9_E2     ||
        Backoffs: []time.Duration{time.Millisecond},                                                                 // | || [B.3] S9_E2B    ||
        MaxRetries: 2, Out: &sec9Log, ErrOut: &sec9Log,                                                              // | || [B.3] S9_E3     ||
    }                                                                                                                // | || [B.3] S9_EGE    ||
    st9a, err := sec9Eng.RunSync("all", false, true, false, false, sec9Manifest.GCPProjectID)                        // | || [B.3] S9_P1     ||
    if err != nil || st9a.Published != 3 {                                                                           // | || [B.3] S9_C1     ||
        return fmt.Errorf("[SEC 9E] SJF pass 1 failed: st=%+v err=%v", st9a, err)                                    // | || [B.3] S9_F1     ||
    }                                                                                                                // | || [B.3] S9_C1E    ||
    if len(sec9UploadOrder) != 3 || sec9UploadOrder[0] != "RAW_SMALL" ||                                             // | || [B.3] S9_C2A    ||
        sec9UploadOrder[1] != "RAW_LARGE" || sec9UploadOrder[2] != "DOC_HUGE" {                                      // | || [B.3] S9_C2B    ||
        return fmt.Errorf("[SEC 9E] SJF order mismatch: got %v", sec9UploadOrder)                                    // | || [B.3] S9_F2     ||
    }                                                                                                                // | || [B.3] S9_C2E    ||
    if sec9ReadonlyInfoCalls != 2 {                                                                                  // | || [B.3] S9_C3     ||
        return fmt.Errorf("[SEC 9D] expected 2 initial quota probes, got %d", sec9ReadonlyInfoCalls)                 // | || [B.3] S9_F3     ||
    }                                                                                                                // | || [B.3] S9_C3E    ||
    if err := os.WriteFile(hugeDocPath, []byte(hugeDocV2), 0o644); err != nil {                                      // | || [B.3] S9_W4     ||
        return err                                                                                                   // | || [B.3] S9_W4E    ||
    }                                                                                                                // | || [B.3] S9_W4F    ||
    st9b, err := sec9Eng.RunSync("all", false, true, false, false, sec9Manifest.GCPProjectID)                        // | || [B.3] S9_P2     ||
    if err != nil || st9b.FullImported != 1 || sec9BatchCalls != 0 || sec9ImportCalls != 2 {                         // | || [B.3] S9_C4     ||
        return fmt.Errorf("[SEC 9B] >32KiB cap failed: st=%+v batch=%d import=%d err=%v",                            // | || [B.3] S9_F4A    ||
            st9b, sec9BatchCalls, sec9ImportCalls, err)                                                              // | || [B.3] S9_F4B    ||
    }                                                                                                                // | || [B.3] S9_C4E    ||
    if sec9ReadonlyInfoCalls != 2 {                                                                                  // | || [B.3] S9_C5     ||
        return fmt.Errorf(                                                                                           // | || [B.3] S9_F5A    ||
            "[SEC 9D] WAL QuotaCache did not reuse quota probe (calls=%d)", sec9ReadonlyInfoCalls)                   // | || [B.3] S9_F5     ||
    }                                                                                                                // | || [B.3] S9_C5E    ||
    return nil                                                                                                     // ==| || [B.3] S9_RET    ||
}                                                                                                                    // | || [B.3] FN_S9E    ||
// RunSelfTest executes the full 9-section offline Drive Bridge fire-drill and manifest gate.                        // | || [B.3] DOC_RS1   ||
//   Parameters: realRepoRoot - workspace root; realManifestPath - live targets JSON; out - writer.                  // | || [B.3] DOC_RS2   ||
//   Returns: nil after printing PASS 9/9 banner, or first section failure error.                                    // | || [B.3] DOC_RS3   ||
//   Invariants: Runs 100% offline inside os.MkdirTemp with automatic defer os.RemoveAll cleanup.                    // | || [B.3] DOC_RS4   ||
//   DAR: [E-LANG-0302 | Rollback] on any of the 9 offline verification sections failing.                            // | || [B.3] DOC_RS5   ||
func RunSelfTest(realRepoRoot string, realManifestPath string, out io.Writer) error {                                // | || [B.3] FN_RS     ||
    tmpRoot, err := os.MkdirTemp("", "omni-drive-bridge-selftest-*")                                                 // | || [B.3] RS_TD     ||
    if err != nil {                                                                                                  // | || [B.3] RS_TE     ||
        return fmt.Errorf("mkdirtemp: %w", err)                                                                      // | || [B.3] RS_TF     ||
    }                                                                                                                // | || [B.3] RS_TEE    ||
    defer os.RemoveAll(tmpRoot)                                                                                      // | || [B.3] RS_DF     ||
    synthManifest, err := selfTestSec1To3(tmpRoot)                                                                   // | || [B.3] RS_13     ||
    if err != nil {                                                                                                  // | || [B.3] RS_13E    ||
        return err                                                                                                   // | || [B.3] RS_13R    ||
    }                                                                                                                // | || [B.3] RS_13F    ||
    realCount, err := selfTestSec4RealManifest(realRepoRoot, realManifestPath)                                       // | || [B.3] RS_4      ||
    if err != nil {                                                                                                  // | || [B.3] RS_4E     ||
        return err                                                                                                   // | || [B.3] RS_4R     ||
    }                                                                                                                // | || [B.3] RS_4F     ||
    if err := selfTestSec5And6Mobile(tmpRoot, synthManifest); err != nil {                                           // | || [B.3] RS_56     ||
        return err                                                                                                   // | || [B.3] RS_56R    ||
    }                                                                                                                // | || [B.3] RS_56F    ||
    kpV1, kpV2, synthRemote, err := selfTestSec7ParserAndLCS()                                                       // | || [B.3] RS_7      ||
    if err != nil {                                                                                                  // | || [B.3] RS_7E     ||
        return err                                                                                                   // | || [B.3] RS_7R     ||
    }                                                                                                                // | || [B.3] RS_7F     ||
    if err := selfTestSec8DeltaAutoHeal(tmpRoot, kpV1, kpV2, synthRemote); err != nil {                              // | || [B.3] RS_8      ||
        return err                                                                                                   // | || [B.3] RS_8R     ||
    }                                                                                                                // | || [B.3] RS_8F     ||
    if err := selfTestSec9HangupAndCache(tmpRoot); err != nil {                                                      // | || [B.3] RS_9      ||
        return err                                                                                                   // | || [B.3] RS_9R     ||
    }                                                                                                                // | || [B.3] RS_9F     ||
    _, _ = fmt.Fprintf(out,                                                                                          // | || [B.3] RS_O1     ||
        "[SELF-TEST] PASS 9/9 (idempotent=0-calls, wal-ratchet=1->5, pending-create=OK, "+                           // | || [B.3] RS_O2     ||
            "retry-403+per-tool-quota=OK, manifest=%d/%d targets, pull-inbox=OK, push-outbox=OK, "+                  // | || [B.3] RS_O3     ||
            "section-parser+lcs-diff=OK, delta-batch+auto-heal=OK, "+                                                // | || [B.3] RS_O4     ||
            "pgid-timeout+32KiB-cap+quota-cache+sjf=OK)\n",                                                          // | || [B.3] RS_O5     ||
        realCount, ExpectedTargets)                                                                                  // | || [B.3] RS_O6     ||
    return nil                                                                                                     // ==| || [B.3] RS_RET    ||
}                                                                                                                    // | || [B.3] FN_RSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Runs all 9 offline bridge safety drills cleanly before touching Google Drive.          : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Decomposes WAL ratchet, 59-target parity, inbox/outbox, LCS diff, auto-heal,     : || [B.4] INTERMED  ||
// ||   :   PGID kills, 32 KiB caps, QuotaCache, and SJF ordering into clean TempDir helpers with zero network RPCs.    : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep deterministic offline fire-drill (`bridge/selftest.go`) gating : || [B.4] ENGINE    ||
// ||   :   CLI `--self-test`, `go test -race`, and `infra/omni` Track 7 runs ahead of Block 4 caliper proofs.          : || [B.4] ENGINE+   ||
// ||   : @body_contract class=go_body.pkg | archetype=operational | subsystems=3 | zero_deps=true | cgo=false          : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=3 | groups=3                 : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Self-Test Harness QA    | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Self-Test Harness 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]-----------+ || [A.0] QA_INDEX  ||
// || | - [class] go_audit.pkg : Zero-I/O calipers, full 6-leaf readiness gate, Signal Triad & 16B `SelfTestProofSheet`.| || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : `VerifySelfTestCalipers()` checking Rev 5, 9 sections & 59 target count.     | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `PreflightSelfTest()` certifying all 6 peer bridge leaves earned batons.     | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `SelfTestTriadGate()` + 4-Signal Quad + `DAR_MAP` fault repair table.        | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Bench Cmds  : Companion `-race` tests & `--self-test` proving all 9 fire-drill sections.   | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : `BuildSelfTestProofSheet()` 16B POD earning baton `0x40` when Valid & Sound. | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`domain=bridge`).                      | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT (idle harness) | -1:ROLLBACK (drill fail) | NULL:HALT (leaf/caliper fail).   | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Self-Test Harness Calipers) | Z=0 CALIBERS ]-------------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Verifies `SelfTestInterfaceRev == 5`, `SelfTestSectionCount == 9`, and `ExpectedTargets == 59`.     | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures no future edit silently drops one of the 9 offline drills or alters target count parity.    | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Pure O(1) predicate enforcing explicit `>=`/`<=` calipers with zero disk or network calls.          | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Always Pass Caliper Verifier ([MIN/REQ]) ]--------------------------------------------------------- | || [A.1.1] CAL_FN  ||
// || | - - [ Group A.1.1.a: VerifySelfTestCalipers ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
// VerifySelfTestCalipers checks Block 2 fire-drill pins and downward mobile relay readiness.                        // | || [A.1] DOC_VC1   ||
//   Parameters: none.                                                                                               // | || [A.1] DOC_VC2   ||
//   Returns: true when Rev 5, 9 sections, 59 targets, and IsMobileReady() hold.                                     // | || [A.1] DOC_VC3   ||
//   Invariants: Pure O(1) read-only check; zero disk or network I/O.                                                // | || [A.1] DOC_VC4   ||
//   DAR: [E-LANG-0304 | Tryte5 243/0xF3 Halt] on harness pin or downward leaf readiness failure.                    // | || [A.1] DOC_VC5   ||
func VerifySelfTestCalipers() bool {                                                                                 // | || [A.1] FN_VC     ||
    return SelfTestInterfaceRev == 5 && SelfTestSectionCount >= 9 && SelfTestSectionCount <= 9 &&                    // | || [A.1] VC_1      ||
        ExpectedTargets >= 59 && ExpectedTargets <= 59 && IsMobileReady()                                          // ==| || [A.1] VC_2      ||
}                                                                                                                    // | || [A.1] FN_VCE    ||
// || | Bounds   : min/max/parity calipers verified non-destructively (rev=5, sections=9, targets=59, zero disk I/O)    | || [A.1] BOUNDS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Full 6-Leaf Downward Closure Gate) | Z=0 VALIDATION ]---------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies all 6 peer bridge leaves (`types`..`mobile`) earned valid batons before CLI runs.          | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Acts as the capstone readiness gate consumed by `cmd/sync_drive_bridge` (`VerifyCmdCalipers`).      | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive `PreflightSelfTest()` querying all 6 peer readiness probes in O(1).                 | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive Harness Preflight ([MIN/REQ]) ]---------------------------------------------------- | || [A.2.1] PRE_FN  ||
// || | - - [ Group A.2.1.a: PreflightSelfTest ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
// PreflightSelfTest validates harness calipers and full 6-leaf downward package readiness.                          // | || [A.2] DOC_PR1   ||
//   Parameters: none.                                                                                               // | || [A.2] DOC_PR2   ||
//   Returns: StatusProceed (+1) when all 6 lower leaves are ready, else StatusHalt (-2).                            // | || [A.2] DOC_PR3   ||
//   Invariants: Zero filesystem, subprocess, or network I/O.                                                        // | || [A.2] DOC_PR4   ||
//   DAR: [E-LANG-0304 | Tryte5 243/0xF3 Halt] on any unready peer bridge leaf.                                      // | || [A.2] DOC_PR5   ||
func PreflightSelfTest() BridgeStatus {                                                                              // | || [A.2] FN_PR     ||
    if !VerifySelfTestCalipers() || !IsTypesReady() || !IsManifestReady() ||                                         // | || [A.2] PR_CAL    ||
        !IsQuotaReady() || !IsDeltaReady() || !IsEngineReady() || !IsMobileReady() {                                 // | || [A.2] PR_C2     ||
        return StatusHalt                                                                                            // | || [A.2] PR_H1     ||
    }                                                                                                                // | || [A.2] PR_F1     ||
    return StatusProceed                                                                                           // ==| || [A.2] PR_OK     ||
}                                                                                                                    // | || [A.2] FN_PRE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Signal Triad & O(1) DAR Map | AUDIT --> CLOSING ]-----------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Evaluates `SelfTestTriadGate()` over synthetic parser invariance and maps drill faults in `DAR_MAP`.| || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Confirms harness prerequisites stay green in O(1) without allocating temporary directories.         | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Runs `PreflightSelfTest()` plus pure in-memory section count & manifest path assertions.            | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Triad Gate & DAR Table ([STD]) ]------------------------------------------------------------------- | || [A.3.1] TRI_FN  ||
// || | - - [ Group A.3.1.a: SelfTestTriadGate & DAR_MAP ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// || | Catch (+1/0)     : Clear when all 6 leaves ready, 9 sections pinned & canonical manifest path valid             | || [A.3] CATCH     ||
// || | Throw (-1)       : Rollback on canonical manifest path or section count drift                                   | || [A.3] THROW     ||
// || | Tripwire (NULL)  : Halt fail-closed if any downward leaf or caliper check fails                                 | || [A.3] TRIPWIRE  ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Self-Test Harness Signal Semantics                  | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3[E-LANG-0304]@R20 | A.2=leaves[E-LANG-0304]@R10 | A.3=B.1[0302]@R15 | A.4=cli[0303]@R5        | || [A.3] DAR_MAP   ||
// SelfTestTriadGate executes Section 3 assertions over harness path and section invariants.                         // | || [A.3] DOC_TG1   ||
//   Parameters: none.                                                                                               // | || [A.3] DOC_TG2   ||
//   Returns: StatusProceed (+1), StatusRollback (-1), or StatusHalt (-2).                                           // | || [A.3] DOC_TG3   ||
//   Invariants: Zero filesystem writes; checks DefaultManifestRel and PendingCreateDriveID pins.                    // | || [A.3] DOC_TG4   ||
//   DAR: [E-LANG-0302 | Rollback] on path pin drift; [E-LANG-0304 | Halt] on preflight failure.                     // | || [A.3] DOC_TG5   ||
func SelfTestTriadGate() BridgeStatus {                                                                              // | || [A.3] FN_TG     ||
    if PreflightSelfTest() != StatusProceed {                                                                        // | || [A.3] TG_PF     ||
        return StatusHalt                                                                                            // | || [A.3] TG_H      ||
    }                                                                                                                // | || [A.3] TG_FI     ||
    if !strings.HasSuffix(DefaultManifestRel, "drive_bridge_targets.json") ||                                        // | || [A.3] TG_CK     ||
        PendingCreateDriveID == "" {                                                                                 // | || [A.3] TG_CK2    ||
        return StatusRollback                                                                                        // | || [A.3] TG_R      ||
    }                                                                                                                // | || [A.3] TG_CKE    ||
    return StatusProceed                                                                                           // ==| || [A.3] TG_OK     ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Companion Race Test Bench | Z=0 EMERGENCE ]---------------------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Binds live `--self-test` and `-race` unit runs exercising all 9 TempDir fire-drill sections.        | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms end-to-end WAL recovery, delta auto-heal, PGID kills, 32KiB caps & SJF offline.            | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Run `GOPROXY=off CGO_ENABLED=0 go run ./cmd/sync_drive_bridge --self-test` inside `infra/bridge/`.  | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Companion Race Verification Bench ([STD]) ]-------------------------------------------------------- | || [A.4.1] EMR_CMD ||
// || | - - [ Group A.4.1.a: Reproducible Offline Verification Command ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
// || | cmd.selftest     : `GOPROXY=off CGO_ENABLED=0 go run ./cmd/sync_drive_bridge --self-test`                       | || [A.4] CMD_ST    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16-Byte Proof Sheet | Z=0 PROOF_SHEET ]---------------------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes Sections A.1..A.4 once (1x) into a 16-byte `SelfTestProofSheet` earning baton `0x40`.   | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets Block 5 and `cmd/sync_drive_bridge` certify the entire `internal/bridge` package in O(1).      | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates calipers + preflight + triad once and sets `EarnedBaton=0x40` only when Valid & Sound.    | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Executable 16B Proof Sheet Constructor ([MIN/REQ]) ]----------------------------------------------- | || [A.5.1] PS_FN   ||
// || | - - [ Group A.5.1.a: BuildSelfTestProofSheet ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// BuildSelfTestProofSheet synthesizes Block 4 A.1..A.4 verdicts into one 16B SelfTestProofSheet.                    // | || [A.5] DOC_PS1   ||
//   Parameters: none.                                                                                               // | || [A.5] DOC_PS2   ||
//   Returns: SelfTestProofSheet with EarnedBaton=0x40 strictly when Valid and Sound.                                // | || [A.5] DOC_PS3   ||
//   Invariants: Zero disk or network calls; chains downward onto all 6 peer bridge leaves cleanly.                  // | || [A.5] DOC_PS4   ||
//   DAR: Populates EscalationCode=BridgeErrTripwire on Halt or BridgeErrFault on Rollback.                          // | || [A.5] DOC_PS5   ||
func BuildSelfTestProofSheet() SelfTestProofSheet {                                                                  // | || [A.5] FN_PS     ||
    s1 := StatusHalt                                                                                                 // | || [A.5] PS_S1     ||
    if VerifySelfTestCalipers() {                                                                                    // | || [A.5] PS_C1     ||
        s1 = StatusProceed                                                                                           // | || [A.5] PS_P1     ||
    }                                                                                                                // | || [A.5] PS_F1     ||
    s2 := PreflightSelfTest()                                                                                        // | || [A.5] PS_S2     ||
    s3 := SelfTestTriadGate()                                                                                        // | || [A.5] PS_S3     ||
    ps := SelfTestProofSheet{                                                                                        // | || [A.5] PS_LIT    ||
        Sec1Verify: int8(s1), Sec2Validate: int8(s2), Sec3Triad: int8(s3), Sec4Emerge: int8(s3),                     // | || [A.5] PS_SECS   ||
    }                                                                                                                // | || [A.5] PS_END    ||
    if s1 == StatusProceed && s2 == StatusProceed && s3 == StatusProceed {                                           // | || [A.5] PS_OK     ||
        ps.EarnedBaton = 0x40                                                                                        // | || [A.5] PS_BTN    ||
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
// ||   : For Everyday Builders: Confirms all 9 offline bridge safety drills are wired cleanly before running.          : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs calipers, `PreflightSelfTest`, `SelfTestTriadGate`, `DAR_MAP`, and         : || [A.6] INTERMED  ||
// ||   :   16B `SelfTestProofSheet` cleanly under `class=go_audit.pkg` (`domain=bridge`).                              : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-I/O Go 1.26 capstone DAR airlock sealing all 6 lower bridge leaves : || [A.6] ENGINE    ||
// ||   :   and releasing baton `0x40` to `cmd/sync_drive_bridge` and Block 5 Flight Card execution.                    : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `BuildSelfTestFlightCard`, `IsSelfTestReady`, status label.      | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : `ProjectSelfTestRailLabel`, `ProjectSelfTestTryte5` & 4 stops.   | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `SelfTestModuleID`, `SelfTestSealed` & Block 4 A.5 proof ref.    | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `CanCommitSelfTest`, `CommitSelfTestCard` & `@closing_contract`. | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Flight Card & Readiness Probes | Z=0 EXEC ]------------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `BuildSelfTestProofSheet()` once (1x), stamps `SelfTestFlightCard` & exposes ready.    | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect certifies all 7 `internal/bridge` leaves in O(1) before CLI or unit suites launch.  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `BuildSelfTestFlightCard`, `IsSelfTestReady`, and `SelfTestStatusLabel` read-only O(1) handshakes.  | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Flight Card & Audit-Gated Readiness Port ([MIN/REQ]) ]---------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Execution & Non-Panicking Readiness Handshake ] - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
// BuildSelfTestFlightCard populates a SelfTestFlightCard once (1x) from Block 4 A.5 Proof Sheet.                    // | || [C.1] DOC_FC1   ||
//   Parameters: none.                                                                                               // | || [C.1] DOC_FC2   ||
//   Returns: SelfTestFlightCard with BatonMask=0x40 strictly when ps.EarnedBaton != 0.                              // | || [C.1] DOC_FC3   ||
//   Invariants: Evaluates BuildSelfTestProofSheet once (1x); zero disk or network calls.                            // | || [C.1] DOC_FC4   ||
//   DAR: Carries EscalationCode for [E-LANG-0302 | Rollback] or [E-LANG-0304 | Halt].                               // | || [C.1] DOC_FC5   ||
func BuildSelfTestFlightCard() SelfTestFlightCard {                                                                  // | || [C.1] FN_FC     ||
    ps := BuildSelfTestProofSheet()                                                                                  // | || [C.1] FC_GATE   ||
    card := SelfTestFlightCard{                                                                                      // | || [C.1] FC_LIT    ||
        DarCode: uint32(ps.EscalationCode), MacroCPI: ps.Sec2Validate, MicroSI: ps.T4Verdict,                        // | || [C.1] FC_VALS   ||
    }                                                                                                                // | || [C.1] FC_END    ||
    if ps.EarnedBaton != 0 {                                                                                         // | || [C.1] FC_IFOK   ||
        card.BatonMask = 0x40                                                                                        // | || [C.1] FC_BTN    ||
    }                                                                                                                // | || [C.1] FC_FI     ||
    return card                                                                                                    // ==| || [C.1] FC_RET    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
// IsSelfTestReady returns true iff SelfTestFlightCard satisfies Commit Law cleanly.                                 // | || [C.1] DOC_RD1   ||
//   Parameters: none.                                                                                               // | || [C.1] DOC_RD2   ||
//   Returns: true when BuildSelfTestFlightCard() passes CanCommitSelfTest().                                        // | || [C.1] DOC_RD3   ||
//   Invariants: Pure O(1) read-only capstone probe consumed by `cmd/sync_drive_bridge` and tests.                   // | || [C.1] DOC_RD4   ||
//   DAR: Returns false on Rollback/Halt without panicking.                                                          // | || [C.1] DOC_RD5   ||
func IsSelfTestReady() bool {                                                                                        // | || [C.1] FN_RDY    ||
    return CanCommitSelfTest(BuildSelfTestFlightCard())                                                            // ==| || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
// SelfTestStatusLabel maps a BridgeStatus value to its canonical Quad-State T4 string token.                        // | || [C.1] DOC_ST1   ||
//   Parameters: st - BridgeStatus code.                                                                             // | || [C.1] DOC_ST2   ||
//   Returns: "+1:PROCEED", "0:AWAIT", "-1:ROLLBACK", or "NULL:HALT".                                                // | || [C.1] DOC_ST3   ||
//   Invariants: Delegates directly to BridgeStatusLabel cleanly.                                                    // | || [C.1] DOC_ST4   ||
//   DAR: [W-LANG-0303 | Await] pure T4 formatter.                                                                   // | || [C.1] DOC_ST5   ||
func SelfTestStatusLabel(st BridgeStatus) string {                                                                   // | || [C.1] FN_STL    ||
    return BridgeStatusLabel(st)                                                                                   // ==| || [C.1] STL_RET   ||
}                                                                                                                    // | || [C.1] FN_STLE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Positions & Double/Triple-Rail Projectors | Z=0 PROJECT ]------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects SelfTestFlightCard onto Double-Rail Macro/Micro labels and Tryte5 sentinel codes.          | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps 9-section offline harness diagnostics symmetric with peer Living Bridge leaves.               | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure O(1) projectors `ProjectSelfTestRailLabel` & `ProjectSelfTestTryte5`.                          | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Double-Rail & Tryte5 Projectors ([MIN/REQ]) ]------------------------------------------------------ | || [C.2.1] PROJ_FN ||
// || | - - [ Group C.2.1.a: Safe-Stop T4 Projectors ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// ProjectSelfTestRailLabel formats a SelfTestFlightCard into its canonical Double-Rail string.                      // | || [C.2] DOC_PR1   ||
//   Parameters: card - value copy of SelfTestFlightCard.                                                            // | || [C.2] DOC_PR2   ||
//   Returns: "CLEAR:PROCEED", "CLEAR:AWAIT", "THROW:ROLLBACK", or "TRIPWIRE:HALT".                                  // | || [C.2] DOC_PR3   ||
//   Invariants: Pure total function; never panics.                                                                  // | || [C.2] DOC_PR4   ||
//   DAR: Projects Macro/Micro health for DAR diagnostics.                                                           // | || [C.2] DOC_PR5   ||
func ProjectSelfTestRailLabel(card SelfTestFlightCard) string {                                                      // | || [C.2] FN_PRJ    ||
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
// ProjectSelfTestTryte5 projects a SelfTestFlightCard onto a Track 0 Tryte5 sentinel (243..246).                    // | || [C.2] DOC_T5A   ||
//   Parameters: card - value copy of SelfTestFlightCard.                                                            // | || [C.2] DOC_T5B   ||
//   Returns: 246 (Proceed), 245 (Await), 244 (Rollback), or 243 (Halt).                                             // | || [C.2] DOC_T5C   ||
//   Invariants: Fail-closed to 243 on non-positive MacroCPI or Halt MicroSI.                                        // | || [C.2] DOC_T5D   ||
//   DAR: 243 -> [E-LANG-0304 | Halt]; 244 -> [E-LANG-0302 | Rollback].                                              // | || [C.2] DOC_T5E   ||
func ProjectSelfTestTryte5(card SelfTestFlightCard) uint8 {                                                          // | || [C.2] FN_T5     ||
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
// || | - proceed  : +1:PROCEED   ( All 6 lower bridge leaves & 9 TempDir fire-drill sections clear )                   | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Offline fire-drill harness resting calmly with zero live Drive RPCs )               | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( [E-LANG-0302]: Any failing self-test section blocks live sync promotion )           | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( [E-LANG-0304]: Unready bridge leaf locks capstone closed fail-closed )              | || [C.2] POS_4     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Module Seal & Block 4 Proof Card Reference | Z=0 RECORD ]---------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `SelfTestModuleID` and `SelfTestSealed` referencing Block 4 `A.5` Proof Sheet.            | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors capstone `internal/bridge` readiness for `cmd/sync_drive_bridge` and `-race` unit tests.    | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Exported constants checked directly by `CanCommitSelfTest`.                                         | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity & Seal Constants ([MIN/REQ]) ]----------------------------------------------------- | || [C.3.1] SEAL_CN ||
// || | - - [ Group C.3.1.a: `SelfTestModuleID` & `SelfTestSealed` ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
// SelfTestModuleID locks canonical package identity matching Block 1 `@id`.                                         // | || [C.3] DOC_ID    ||
const SelfTestModuleID string = "omnicode.track7.infra.bridge.selftest"                                            // ==| || [SEAL] ID       ||
// SelfTestSealed marks Block 5 completion and Commit Law sealing readiness (`1`).                                   // | || [C.3] DOC_SL    ||
const SelfTestSealed uint8 = 1                                                                                     // ==| || [SEAL] SEALED   ||
// || | proof_sheet_ref : Block 4 A.5 (`BuildSelfTestProofSheet`, VALID+SOUND) | coordinate : v0.2.0-dev                | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Commit Law Predicates & @closing_contract | Z=0 COMMIT ]--------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law via `CanCommitSelfTest` and `CommitSelfTestCard` plus `@closing_contract`.      | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees capstone harness clears calipers before granting `cmd/sync_drive_bridge` entry.          | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Pure O(1) Commit Law predicates guarding baton `0x40`.                                              | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicates ([STD]) ]-------------------------------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: `CanCommitSelfTest` & `CommitSelfTestCard` ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
// CanCommitSelfTest returns true strictly when card satisfies SelfTest Commit Law invariants.                       // | || [C.4] DOC_CAN1  ||
//   Parameters: card - value copy of SelfTestFlightCard.                                                            // | || [C.4] DOC_CAN2  ||
//   Returns: true iff SelfTestSealed==1, BatonMask!=0, DarCode==0, MacroCPI>0, MicroSI>=0 & pad==0.                 // | || [C.4] DOC_CAN3  ||
//   Invariants: Pure O(1) Commit Law gate; never mutates state.                                                     // | || [C.4] DOC_CAN4  ||
//   DAR: Refusal blocks unverified CLI promotion cleanly.                                                           // | || [C.4] DOC_CAN5  ||
func CanCommitSelfTest(card SelfTestFlightCard) bool {                                                               // | || [C.4] FN_CAN    ||
    return SelfTestSealed == 1 && SelfTestModuleID != "" && card.BatonMask != 0 &&                                   // | || [C.4] CAN_1     ||
        card.DarCode == 0 && card.MacroCPI > 0 &&                                                                    // | || [C.4] CAN_2A    ||
        card.MicroSI >= int8(StatusAwait) && card.Reserved == 0                                                    // ==| || [C.4] CAN_2     ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
// CommitSelfTestCard verifies CanCommitSelfTest before granting capstone commit clearance.                          // | || [C.4] DOC_CMT1  ||
//   Parameters: card - value copy of SelfTestFlightCard.                                                            // | || [C.4] DOC_CMT2  ||
//   Returns: nil on pass_on/rest, or ErrSelfTestFault on Commit Law refusal.                                        // | || [C.4] DOC_CMT3  ||
//   Invariants: Atomic Commit Law gate blocking unverified harness promotion.                                       // | || [C.4] DOC_CMT4  ||
//   DAR: [E-LANG-0302 | Rollback] / [E-LANG-0304 | Halt] on Commit Law refusal.                                     // | || [C.4] DOC_CMT5  ||
func CommitSelfTestCard(card SelfTestFlightCard) error {                                                             // | || [C.4] FN_CMT    ||
    if !CanCommitSelfTest(card) {                                                                                    // | || [C.4] CMT_CHK   ||
        return ErrSelfTestFault                                                                                      // | || [C.4] CMT_ERR   ||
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
// ||   : For Everyday Builders: Confirms all 9 offline bridge safety drills stand green before live uploads run.       : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Pairs Double-Rail Macro/Micro reporting, Sandwich execution, readiness probes,   : || [C.5] INTERMED  ||
// ||   :   and 4-level closing contracts at `+1:STANDARD` for `bridge/selftest.go`.                                    : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-external-dep Go 1.26 capstone Block 5 port publishing              : || [C.5] ENGINE    ||
// ||   :   `SelfTestModuleID`, `SelfTestSealed`, `SelfTestFlightCard` & derived ALGO-02 V2 3rd key cleanly.            : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : All 6 lower leaves & 9 TempDir drills clear; capstone baton `0x40`.        : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Harness holds calmly at rest with zero network or live Drive writes.       : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk Closing <-- Audit <-- Body isolates failing fire-drill sec.   : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken lower leaf or caliper locks capstone closed fail-closed.            : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Numbers 32:6 (open:WEB) [C19.108[00---]]                                                 : || [C.5] 3RD_KEY   ||
// ||   :   "Moses said to the children of Gad, and to the children of Reuben..."                                       : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
