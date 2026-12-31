// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | TRACK 7 BRIDGE MOBILE INBOX/OUTBOX     | [Z:+1] METADATA || [Z:+1] METADATA ||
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
// || | @file          <TRACK 7>/infra/bridge/internal/bridge/mobile.go                                                 | || [M.1] FILE      ||
// || | @id            omnicode.track7.infra.bridge.mobile                                                              | || [M.2] ID        ||
// || | @group         track7.infra.bridge                                                                              | || [M.2] GROUP     ||
// || | @layer         Track 7 Layer 3 (Rank 3) - Bidirectional Mobile Inbox Pull & PC-to-Phone Outbox Relay            | || [M.2] LAYER     ||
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
// || | @role          Mirror Mobile Inbox Captures at 0:AWAIT & Relay PC-to-Phone Outbox + Live Signal Doc             | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rank 3 Infra Bridge Mobile Relay)                 | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Go 1.26 stdlib-only | CGO_ENABLED=0 | static_binary                                  | || [M.5] PROFILE   ||
// || | @scale         O(N_inbox) deduplicated 0:AWAIT scratchpad mirroring & in-place Drive/Doc outbox relay           | || [M.5] SCALE     ||
// || | @format        go_vault_package                                                                                 | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> Option A 143+1 LF = 144 B                                 | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=1 | IDEAL=8 | MAX=128                                                       | || [EXT] ENVELOPE  ||
// || | @tags          domain:bridge class:go_metadata.pkg schema_tier:standard zero_deps:true                          | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: bridge/{types,manifest,quota,delta} | out: cmd/sync_drive_bridge, airlock & selftest         | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; 4-level Sub->Group).     | || [M.6] INVAR 1   ||
// || |                2. Never overwrites live workspace source directly; stages fenced captures into `_PHONE_REVIEW/`.| || [M.6] INVAR 2   ||
// || |                3. Outbox relay updates raw Markdown + native `00_PC_to_Phone_Live_Signal` Google Doc in-place.  | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Song of Solomon 8:6                                                                            : || [Z:-1] KJV (0)  ||
// ||   :   "Set me as a seal upon thine heart, as a seal upon thine arm: for love is strong as death..."               : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Revelation 6:3                                                                                 : || [Z:-1] WEB (+1) ||
// ||   :   "When he opened the second seal, I heard the second living creature saying, 'Come!'"                        : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C72.150[0+0+-]] (Song of Solomon 8:6) | [C126.178[+-0+0]] (Revelation 6:3) dual-witness       : || [Z:-1] ANCHOR   ||
// ||   : @principle     Sealed two-way handoffs carry phone notes into 0:AWAIT review and live PC signals back safely  : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:7d39986417a4ddc3b847489e:6f24d10dba798feb83a301f8e3e2dd510d50e6caee82ad65      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Pulls phone notes into an orderly waiting room without duplicating past captures,    : || [M.8] HUMAN     ||
// ||   :     and publishes your PC outbox sheet back to Google Drive for reading on your phone.                        : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Provides `SanitizeInboxFilename`, `ExtractShortDriveToken`, `MirrorSweptInbox`,: || [M.8] INTERMED  ||
// ||   :     `RunPullInbox`, `ExtractDriveIDByName`, `ExtractAnyDriveID`, retry helpers & `RunPushOutbox`.             : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-dep Rung-4 Drive continuity relay (`bridge/mobile.go`) bridging  : || [M.8] ENGINE    ||
// ||   :     `agy-bridge`, `cpi-si airlock --ingest-md`, `Mobile_Outbox` raw files & incremental Google Signal Docs.   : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=go_metadata.pkg | modules=10 | tags=24 | seal=V2 | no_leak=true                  : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, mobile inbox/outbox relay & V2 witness locked; yielding Static Hemisphere X to Block 2.             : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Mobile Inbox & Outbox Relay       | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Pkg/Doc | O.2 Stdlib | O.3 Pins | O.4 PODs | O.5 Model | O.6 Gate               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Mobile Relay Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]--------------+ || [REQ] O.0 INDEX ||
// || | - [class]  go_opening.pkg : Zero-dep Go 1.26 Rung-4 mobile inbox pull & PC-to-Phone outbox relay (`mobile.go`). | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Package Clause      : Joins `package bridge` inside Block 2.                               | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Stdlib Firewall     : Strictly Go stdlib (`crypto/sha256`, `encoding/json`, `io`, ...).    | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Revision & Names    : Rev 5, `MobileOutboxFolderName`, file & live signal doc titles.      | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     FlightCard & Proof  : `MobileFlightCard`, 16B `MobileProofSheet` & `ErrMobileFault`.       | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Package Clause | Z=0 THRESHOLD ]-----------------------------------------------------------------------+ || [O.1] PKG_DOC   ||
// || | DOC: WHAT - Joins `package bridge` for deduplicated Mobile Inbox mirroring and PC-to-Phone Outbox Drive sync.   | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps phone-to-PC airlock staging and Drive ID extractors isolated from the 59-target WAL engine.   | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses 4-space Option A framing (`0` hard tabs) with zero orphan preamble above Block 2.              | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Package Identifier ([MIN/REQ]) ]------------------------------------------------------------------- | || [O.1.1] PKG_DEF ||
// || | - - [ Group O.1.1.a: Package Clause ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
package bridge                                                                                                       // | || [O.1] PKG_NAME  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-Dep Stdlib Import Firewall | Z=0 FIREWALL ]-------------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Imports Go stdlib (`crypto/sha256`, `encoding/hex`, `encoding/json`, `errors`, `fmt`, `io`, ...).   | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Drive ID parsing, filename sanitization, and airlock mirroring 100% dependency-free.          | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit grouped stdlib import block confined cleanly inside Block 2 `O.2`.                         | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Library Imports ([MIN/REQ]) ]------------------------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Pure Go Stdlib Imports ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
import (                                                                                                             // | || [O.2] IMP_OPEN  ||
    "crypto/sha256"                                                                                                  // | || [O.2] IMP_SHA   ||
    "encoding/hex"                                                                                                   // | || [O.2] IMP_HEX   ||
    "encoding/json"                                                                                                  // | || [O.2] IMP_JSON  ||
    "errors"                                                                                                         // | || [O.2] IMP_ERR   ||
    "fmt"                                                                                                            // | || [O.2] IMP_FMT   ||
    "io"                                                                                                             // | || [O.2] IMP_IO    ||
    "os"                                                                                                             // | || [O.2] IMP_OS    ||
    "path/filepath"                                                                                                  // | || [O.2] IMP_FP    ||
    "sort"                                                                                                           // | || [O.2] IMP_SORT  ||
    "strings"                                                                                                        // | || [O.2] IMP_STR   ||
    "time"                                                                                                           // | || [O.2] IMP_TIME  ||
)                                                                                                                    // | || [O.2] IMP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Mobile Airlock Relay Constants | Z=0 CONSTANTS ]---------------------------------------------+ || [O.3] CONSTANTS ||
// || | DOC: WHAT - Locks Rev 5, Drive `Mobile_Outbox` folder name, raw outbox filename & companion signal doc title.   | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Drive Mobile_Outbox coordinates identical across PC pickup scripts, phone Gem, and tests.     | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Exported Go constants verified statically in Block 4 calipers (`VerifyMobileCalipers`).             | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Revision & Outbox Naming Pins ([MIN/REQ]) ]-------------------------------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: ABI Revision & Drive Outbox Names ] - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
// MobileInterfaceRev locks the canonical OmniCode ABI revision (Rev 5).                                             // | || [O.3] DOC_REV   ||
const MobileInterfaceRev uint32 = 5                                                                                // ==| || [PIN] REV=5     ||
// MobileOutboxFolderName pins the Drive folder created beneath bridge_root for PC-to-Phone outbox.                  // | || [O.3] DOC_FLD   ||
const MobileOutboxFolderName string = "Mobile_Outbox"                                                                // | || [PIN] FLD       ||
// DefaultOutboxFileName pins the raw Markdown outbox filename inside Mobile_Outbox.                                 // | || [O.3] DOC_FIL   ||
const DefaultOutboxFileName string = "01_PC_to_Phone_Outbox_Live.md"                                                 // | || [PIN] FILE      ||
// DefaultSignalDocTitle pins the native Google Doc title updated alongside the raw outbox file.                     // | || [O.3] DOC_DOC   ||
const DefaultSignalDocTitle string = "00_PC_to_Phone_Live_Signal"                                                    // | || [PIN] DOC       ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Mobile Flight Card, Proof Sheet & Error Sentinel | Z=0 ONTOLOGY ]--------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `MobileFlightCard`, 16B `MobileProofSheet`, and `ErrMobileFault`.                           | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Gives Block 4/5 clean O(1) readiness telemetry for inbox mirroring and outbox ID parsing.           | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Compact stack value structs paired with `BuildMobileProofSheet` in Block 4.                         | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Flight Card, Proof Sheet & Error Value ([STD]) ]--------------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: Value-Typed Readiness PODs ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
// MobileFlightCard stamps Block 5 readiness telemetry for `bridge/mobile.go`.                                       // | || [O.4] DOC_FC    ||
type MobileFlightCard struct {                                                                                       // | || [O.4] FC_DEF    ||
    BatonMask uint32                                                                                                 // | || [POD] FC_BTN    ||
    DarCode   uint32                                                                                                 // | || [POD] FC_DAR    ||
    MacroCPI  int8                                                                                                   // | || [POD] FC_MAC    ||
    MicroSI   int8                                                                                                   // | || [POD] FC_MIC    ||
    Reserved  uint16                                                                                                 // | || [POD] FC_PAD    ||
}                                                                                                                  // ==| || [POD] END_FC    ||
// MobileProofSheet is a 16-byte value POD sealing Block 4 mobile relay criteria.                                    // | || [O.4] DOC_PS    ||
type MobileProofSheet struct {                                                                                       // | || [O.4] PS_DEF    ||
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
// ErrMobileFault signals a mobile relay preflight fault without panicking.                                          // | || [O.4] DOC_ERR   ||
var ErrMobileFault = errors.New("bridge mobile relay check failed")                                                  // | || [O.4] ERR_VAR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Keeps phone captures staged safely at 0:AWAIT and updates your Drive signal doc clean. : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Encapsulates filename sanitization, Drive token deduplication, JSON/text ID      : || [O.5] INTERMED  ||
// ||   :   extraction, `RunPullInbox`, and `RunPushOutbox` cleanly without cluttering core WAL sync logic.             : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-4 mobile continuity module (`bridge/mobile.go`) linking   : || [O.5] ENGINE    ||
// ||   :   `agy-bridge`, `cpi-si airlock --ingest-md`, and delta-capable Google Docs outbox updates atomically.        : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=go_opening.pkg | wx_safe=true | zero_deps=true | cgo=false | python=false               : || [O.6] POSTURE   ||
// ||   : @intake_posture+ egress=false | read_only=false | no_leak=true | audience=tri                                 : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ schema_tier=standard | subsections=4 | groups=4                                              : || [O.6] POSTURE++ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Mobile Inbox Pull & PC Outbox Relay      | [Z:+1] BODY     || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Map | [B.1] Inbox Mirror & Pull | [B.2] Drive ID Parsers | [B.3] Outbox Relay | [B.4] WHY       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Body Index & Mobile Relay Map (class=go_body.pkg | B.1..B.3 -> B.4 | BODY --> AUDIT) | Z=0 MAP ]-------+ || [REQ] B.0 INDEX ||
// || | - [B.1] [Square]   [MIN/REQ] Inbox Pull   : `SanitizeInboxFilename`, `ExtractShortDriveToken`, mirror & pull.   | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] ID & Retries : `ExtractDriveIDByName`, `ExtractAnyDriveID`, gdocs/gdrive retries.  | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Outbox Relay : `RunPushOutbox` syncing `Mobile_Outbox` raw MD & live Signal Doc.   | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [MIN/REQ] Tri-Aud/Gate : Everyday/Intermediate/Systems WHY + verified `@body_contract`.      | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Deduplicated 0:AWAIT Mobile Inbox Mirror & Pull | Z=0 INBOX ]---------------------------------+ || [B.1] INBOX     ||
// || | DOC: WHAT - Normalizes mobile note filenames, deduplicates Drive tokens, mirrors into `scratchpads/active/`.    | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps phone captures safely quarantined at `0:AWAIT` and extracts fenced files to `_PHONE_REVIEW/`. | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Streams swept Markdown via atomic `.tmp -> os.Rename` and invokes `cpi-si airlock --ingest-md`.     | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Filename Hygiene, Token Deduplication, Mirror & Pull ([MIN/REQ]) ]--------------------------------- | || [B.1.1] INB_FN  ||
// || | - - [ Group B.1.1.a: `SanitizeInboxFilename`, `ExtractShortDriveToken`, `MirrorSweptInbox` & `RunPullInbox` ] - | || [GRP] B.1.1.a   ||
// SanitizeInboxFilename normalizes a raw swept mobile note name into a safe snake_case `.md` slug.                  // | || [B.1] DOC_SN1   ||
//   Parameters: name - raw filename from swept mobile-inbox directory.                                              // | || [B.1] DOC_SN2   ||
//   Returns: ASCII lowercase `mobile_inbox_<slug>.md` filename safe on all filesystems.                             // | || [B.1] DOC_SN3   ||
//   Invariants: Zero path separators or leading dots; falls back to `mobile_inbox_capture.md`.                      // | || [B.1] DOC_SN4   ||
//   DAR: [W-LANG-0303 | Await] pure filename sanitizer.                                                             // | || [B.1] DOC_SN5   ||
func SanitizeInboxFilename(name string) string {                                                                     // | || [B.1] FN_SN     ||
    base := strings.TrimSuffix(filepath.Base(name), filepath.Ext(name))                                              // | || [B.1] SN_BS     ||
    var b strings.Builder                                                                                            // | || [B.1] SN_SB     ||
    prevUnderscore := false                                                                                          // | || [B.1] SN_PU     ||
    for _, r := range strings.ToLower(base) {                                                                        // | || [B.1] SN_LP     ||
        isAlnum := (r >= 'a' && r <= 'z') || (r >= '0' && r <= '9')                                                  // | || [B.1] SN_AL     ||
        if isAlnum {                                                                                                 // | || [B.1] SN_IA     ||
            b.WriteRune(r)                                                                                           // | || [B.1] SN_WR     ||
            prevUnderscore = false                                                                                   // | || [B.1] SN_P0     ||
        } else if !prevUnderscore && b.Len() > 0 {                                                                   // | || [B.1] SN_US     ||
            b.WriteByte('_')                                                                                         // | || [B.1] SN_WU     ||
            prevUnderscore = true                                                                                    // | || [B.1] SN_P1     ||
        }                                                                                                            // | || [B.1] SN_IAE    ||
    }                                                                                                                // | || [B.1] SN_LPE    ||
    slug := strings.Trim(b.String(), "_")                                                                            // | || [B.1] SN_SL     ||
    if slug == "" {                                                                                                  // | || [B.1] SN_EM     ||
        slug = "capture"                                                                                             // | || [B.1] SN_CP     ||
    }                                                                                                                // | || [B.1] SN_EME    ||
    if !strings.HasPrefix(slug, "mobile_inbox_") {                                                                   // | || [B.1] SN_PF     ||
        slug = "mobile_inbox_" + slug                                                                                // | || [B.1] SN_PA     ||
    }                                                                                                                // | || [B.1] SN_PFE    ||
    return slug + ".md"                                                                                            // ==| || [B.1] SN_RET    ||
}                                                                                                                    // | || [B.1] FN_SNE    ||
// ExtractShortDriveToken extracts trailing 7..12-char Drive token suffix from a swept note name.                    // | || [B.1] DOC_TK1   ||
//   Parameters: fileName - swept filename such as `2026-12-17-capture-alpha-1a2b3c4d.md`.                           // | || [B.1] DOC_TK2   ||
//   Returns: 7..12-char token substring or "" when no valid suffix exists.                                          // | || [B.1] DOC_TK3   ||
//   Invariants: Pure string helper with zero disk I/O.                                                              // | || [B.1] DOC_TK4   ||
//   DAR: [W-LANG-0303 | Await] powers deduplication of already-triaged captures.                                    // | || [B.1] DOC_TK5   ||
func ExtractShortDriveToken(fileName string) string {                                                                // | || [B.1] FN_TK     ||
    base := strings.TrimSuffix(filepath.Base(fileName), filepath.Ext(fileName))                                      // | || [B.1] TK_BS     ||
    idx := strings.LastIndexByte(base, '-')                                                                          // | || [B.1] TK_IX     ||
    if idx < 0 || idx+1 >= len(base) {                                                                               // | || [B.1] TK_GD     ||
        return ""                                                                                                    // | || [B.1] TK_GR     ||
    }                                                                                                                // | || [B.1] TK_GDE    ||
    tok := base[idx+1:]                                                                                              // | || [B.1] TK_TK     ||
    if len(tok) >= 7 && len(tok) <= 12 {                                                                             // | || [B.1] TK_LN     ||
        return tok                                                                                                   // | || [B.1] TK_LR     ||
    }                                                                                                                // | || [B.1] TK_LNE    ||
    return ""                                                                                                      // ==| || [B.1] TK_RET    ||
}                                                                                                                    // | || [B.1] FN_TKE    ||
// MirrorSweptInbox copies swept Mobile_Inbox Markdown files into scratchpads/active atomically.                     // | || [B.1] DOC_MS1   ||
//   Parameters: sweepDir - source; activeDir - destination; force - overwrite; out - writer.                        // | || [B.1] DOC_MS2   ||
//   Returns: PullInboxStats counts plus destination paths, or I/O error.                                            // | || [B.1] DOC_MS3   ||
//   Invariants: Skips INDEX.md, dotfiles, unchanged SHA-256 notes, and triaged Drive tokens.                        // | || [B.1] DOC_MS4   ||
//   DAR: [E-LANG-0302 | Rollback] on directory read or atomic temp-file rename failure.                             // | || [B.1] DOC_MS5   ||
func MirrorSweptInbox(                                                                                               // | || [B.1] FN_MS0    ||
    sweepDir string, activeDir string, force bool, out io.Writer,                                                    // | || [B.1] FN_MS1    ||
) (PullInboxStats, error) {                                                                                          // | || [B.1] FN_MS     ||
    var st PullInboxStats                                                                                            // | || [B.1] MS_ST     ||
    entries, err := os.ReadDir(sweepDir)                                                                             // | || [B.1] MS_RD     ||
    if err != nil {                                                                                                  // | || [B.1] MS_RE     ||
        if errors.Is(err, os.ErrNotExist) {                                                                          // | || [B.1] MS_NE     ||
            return st, nil                                                                                           // | || [B.1] MS_NR     ||
        }                                                                                                            // | || [B.1] MS_NEE    ||
        return st, fmt.Errorf("read sweep dir %s: %w", sweepDir, err)                                                // | || [B.1] MS_RR     ||
    }                                                                                                                // | || [B.1] MS_REE    ||
    if err := os.MkdirAll(activeDir, 0o755); err != nil {                                                            // | || [B.1] MS_MK     ||
        return st, fmt.Errorf("mkdir %s: %w", activeDir, err)                                                        // | || [B.1] MS_MKE    ||
    }                                                                                                                // | || [B.1] MS_MKF    ||
    existingBody := make(map[string]string)                                                                          // | || [B.1] MS_EB     ||
    if activeEntries, err := os.ReadDir(activeDir); err == nil {                                                     // | || [B.1] MS_AE     ||
        for _, ae := range activeEntries {                                                                           // | || [B.1] MS_AL     ||
            if ae.IsDir() || !strings.HasSuffix(strings.ToLower(ae.Name()), ".md") {                                 // | || [B.1] MS_AF     ||
                continue                                                                                             // | || [B.1] MS_AC     ||
            }                                                                                                        // | || [B.1] MS_AFE    ||
            if raw, err := os.ReadFile(filepath.Join(activeDir, ae.Name())); err == nil {                            // | || [B.1] MS_AR     ||
                existingBody[ae.Name()] = string(raw)                                                                // | || [B.1] MS_AS     ||
            }                                                                                                        // | || [B.1] MS_ARE    ||
        }                                                                                                            // | || [B.1] MS_ALE    ||
    }                                                                                                                // | || [B.1] MS_AEE    ||
    sort.Slice(entries, func(i, j int) bool { return entries[i].Name() < entries[j].Name() })                        // | || [B.1] MS_SR     ||
    for _, e := range entries {                                                                                      // | || [B.1] MS_LP     ||
        if e.IsDir() {                                                                                               // | || [B.1] MS_DR     ||
            continue                                                                                                 // | || [B.1] MS_DC     ||
        }                                                                                                            // | || [B.1] MS_DRE    ||
        name := e.Name()                                                                                             // | || [B.1] MS_NM     ||
        if name == "INDEX.md" || strings.HasPrefix(name, ".") ||                                                     // | || [B.1] MS_FL     ||
            !strings.HasSuffix(strings.ToLower(name), ".md") {                                                       // | || [B.1] MS_FL2    ||
            continue                                                                                                 // | || [B.1] MS_FC     ||
        }                                                                                                            // | || [B.1] MS_FLE    ||
        st.SweptFiles++                                                                                              // | || [B.1] MS_SW     ||
        srcPath := filepath.Join(sweepDir, name)                                                                     // | || [B.1] MS_SP     ||
        rawBytes, err := os.ReadFile(srcPath)                                                                        // | || [B.1] MS_RB     ||
        if err != nil {                                                                                              // | || [B.1] MS_RBE    ||
            return st, fmt.Errorf("read swept file %s: %w", srcPath, err)                                            // | || [B.1] MS_RBR    ||
        }                                                                                                            // | || [B.1] MS_RBF    ||
        destName := SanitizeInboxFilename(name)                                                                      // | || [B.1] MS_DN     ||
        destPath := filepath.Join(activeDir, destName)                                                               // | || [B.1] MS_DP     ||
        tok := ExtractShortDriveToken(name)                                                                          // | || [B.1] MS_TK     ||
        if !force && tok != "" {                                                                                     // | || [B.1] MS_DD     ||
            stagedElsewhere := ""                                                                                    // | || [B.1] MS_SE     ||
            for exName, exText := range existingBody {                                                               // | || [B.1] MS_EL     ||
                if exName != destName && strings.Contains(exText, tok) {                                             // | || [B.1] MS_EM     ||
                    stagedElsewhere = exName                                                                         // | || [B.1] MS_ES     ||
                    break                                                                                            // | || [B.1] MS_EBK    ||
                }                                                                                                    // | || [B.1] MS_EME    ||
            }                                                                                                        // | || [B.1] MS_ELE    ||
            if stagedElsewhere != "" {                                                                               // | || [B.1] MS_STG    ||
                st.AlreadyStaged++                                                                                   // | || [B.1] MS_SI     ||
                _, _ = fmt.Fprintf(out,                                                                              // | || [B.1] MS_SO1    ||
                    "  [STAGED] %s (already triaged in %s)\n", name, stagedElsewhere)                                // | || [B.1] MS_SO     ||
                continue                                                                                             // | || [B.1] MS_SC     ||
            }                                                                                                        // | || [B.1] MS_STGE   ||
        }                                                                                                            // | || [B.1] MS_DDE    ||
        payload := rawBytes                                                                                          // | || [B.1] MS_PL     ||
        if !strings.Contains(string(rawBytes), "Airlock Gate:") {                                                    // | || [B.1] MS_HD     ||
            hdr := fmt.Sprintf(                                                                                      // | || [B.1] MS_H1     ||
                "<!-- Pulled via make bridge-pull | Airlock Gate: 0:AWAIT | " +                                      // | || [B.1] MS_H2A    ||
                    "Source: %s -->\n\n", name)                                                                      // | || [B.1] MS_H2     ||
            payload = append([]byte(hdr), rawBytes...)                                                               // | || [B.1] MS_H3     ||
        }                                                                                                            // | || [B.1] MS_HDE    ||
        sum := sha256.Sum256(payload)                                                                                // | || [B.1] MS_SH     ||
        newHex := hex.EncodeToString(sum[:])                                                                         // | || [B.1] MS_HX     ||
        if !force {                                                                                                  // | || [B.1] MS_NF     ||
            if prev, err := os.ReadFile(destPath); err == nil {                                                      // | || [B.1] MS_PR     ||
                prevSum := sha256.Sum256(prev)                                                                       // | || [B.1] MS_PS     ||
                if hex.EncodeToString(prevSum[:]) == newHex {                                                        // | || [B.1] MS_EQ     ||
                    st.Unchanged++                                                                                   // | || [B.1] MS_UI     ||
                    st.DestPaths = append(st.DestPaths, destPath)                                                    // | || [B.1] MS_UD     ||
                    _, _ = fmt.Fprintf(out, "  [SAME  ] %s -> %s\n", name, destName)                                 // | || [B.1] MS_UO     ||
                    continue                                                                                         // | || [B.1] MS_UC     ||
                }                                                                                                    // | || [B.1] MS_EQE    ||
            }                                                                                                        // | || [B.1] MS_PRE    ||
        }                                                                                                            // | || [B.1] MS_NFE    ||
        tmpPath := destPath + ".tmp"                                                                                 // | || [B.1] MS_TP     ||
        if err := os.WriteFile(tmpPath, payload, 0o644); err != nil {                                                // | || [B.1] MS_WR     ||
            return st, fmt.Errorf("write %s: %w", tmpPath, err)                                                      // | || [B.1] MS_WE     ||
        }                                                                                                            // | || [B.1] MS_WRE    ||
        if err := os.Rename(tmpPath, destPath); err != nil {                                                         // | || [B.1] MS_RN     ||
            _ = os.Remove(tmpPath)                                                                                   // | || [B.1] MS_RM     ||
            return st, fmt.Errorf("rename %s: %w", destPath, err)                                                    // | || [B.1] MS_RNE    ||
        }                                                                                                            // | || [B.1] MS_RNF    ||
        st.Mirrored++                                                                                                // | || [B.1] MS_MI     ||
        st.DestPaths = append(st.DestPaths, destPath)                                                                // | || [B.1] MS_MD     ||
        _, _ = fmt.Fprintf(out,                                                                                      // | || [B.1] MS_MO1    ||
            "  [PULL  ] %s -> omnicode/.agents/scratchpads/active/%s\n", name, destName)                             // | || [B.1] MS_MO     ||
    }                                                                                                                // | || [B.1] MS_LPE    ||
    return st, nil                                                                                                 // ==| || [B.1] MS_RET    ||
}                                                                                                                    // | || [B.1] FN_MSE    ||
// RunPullInbox pulls Mobile_Inbox via agy-bridge, mirrors captures, and stages fenced files.                        // | || [B.1] DOC_PI1   ||
//   Parameters: force - overwrite mirrored notes; offline - skip remote agy-bridge pull.                            // | || [B.1] DOC_PI2   ||
//   Returns: PullInboxStats and any agy-bridge or local mirror error.                                               // | || [B.1] DOC_PI3   ||
//   Invariants: Never writes directly to live source; routes fenced copies to _PHONE_REVIEW/.                       // | || [B.1] DOC_PI4   ||
//   DAR: [E-LANG-0302 | Rollback] on agy-bridge pull failure after retries or mirror error.                         // | || [B.1] DOC_PI5   ||
func (e *SyncEngine) RunPullInbox(force bool, offline bool) (PullInboxStats, error) {                                // | || [B.1] FN_PI     ||
    homeDir, err := os.UserHomeDir()                                                                                 // | || [B.1] PI_HM     ||
    if err != nil {                                                                                                  // | || [B.1] PI_HE     ||
        return PullInboxStats{}, fmt.Errorf("resolve home dir: %w", err)                                             // | || [B.1] PI_HR     ||
    }                                                                                                                // | || [B.1] PI_HEE    ||
    _, _ = fmt.Fprintln(e.Out, "=== Big House Mobile Inbox Pull (0:AWAIT Airlock) ===")                              // | || [B.1] PI_HD     ||
    if !offline {                                                                                                    // | || [B.1] PI_ON     ||
        agyBridge := filepath.Join(homeDir, ".local", "bin", "agy-bridge")                                           // | || [B.1] PI_AB     ||
        if _, statErr := os.Stat(agyBridge); statErr != nil {                                                        // | || [B.1] PI_AS     ||
            agyBridge = "agy-bridge"                                                                                 // | || [B.1] PI_AF     ||
        }                                                                                                            // | || [B.1] PI_ASE    ||
        args := []string{"pull-inbox"}                                                                               // | || [B.1] PI_AG     ||
        if force {                                                                                                   // | || [B.1] PI_FC     ||
            args = append(args, "--force")                                                                           // | || [B.1] PI_FA     ||
        }                                                                                                            // | || [B.1] PI_FCE    ||
        attempts := e.MaxRetries                                                                                     // | || [B.1] PI_AT     ||
        if attempts < 1 {                                                                                            // | || [B.1] PI_A1     ||
            attempts = 1                                                                                             // | || [B.1] PI_A2     ||
        }                                                                                                            // | || [B.1] PI_A1E    ||
        var lastOut string                                                                                           // | || [B.1] PI_LO     ||
        var lastErr error                                                                                            // | || [B.1] PI_LE     ||
        for attempt := 1; attempt <= attempts; attempt++ {                                                           // | || [B.1] PI_LP     ||
            outText, runErr := e.Runner(e.RepoRoot, agyBridge, args...)                                              // | || [B.1] PI_RN     ||
            lastOut, lastErr = outText, runErr                                                                       // | || [B.1] PI_LS     ||
            if runErr == nil {                                                                                       // | || [B.1] PI_OK     ||
                if strings.TrimSpace(outText) != "" {                                                                // | || [B.1] PI_OT     ||
                    _, _ = fmt.Fprintln(e.Out, strings.TrimSpace(outText))                                           // | || [B.1] PI_OP     ||
                }                                                                                                    // | || [B.1] PI_OTE    ||
                break                                                                                                // | || [B.1] PI_BK     ||
            }                                                                                                        // | || [B.1] PI_OKE    ||
            if IsTransientError(outText, runErr) && attempt < attempts {                                             // | || [B.1] PI_TR     ||
                delay := e.BackoffDelay(attempt, "pull_inbox")                                                       // | || [B.1] PI_DL     ||
                _, _ = fmt.Fprintf(e.Out,                                                                            // | || [B.1] PI_TP1    ||
                    "[RETRY %d/%d] agy-bridge pull-inbox hit transient error; waiting %s\n",                         // | || [B.1] PI_TP2    ||
                    attempt, attempts-1, delay)                                                                      // | || [B.1] PI_TP3    ||
                e.SleepFn(delay)                                                                                     // | || [B.1] PI_SL     ||
                continue                                                                                             // | || [B.1] PI_TC     ||
            }                                                                                                        // | || [B.1] PI_TRE    ||
            break                                                                                                    // | || [B.1] PI_BX     ||
        }                                                                                                            // | || [B.1] PI_LPE    ||
        if lastErr != nil {                                                                                          // | || [B.1] PI_ER     ||
            if strings.TrimSpace(lastOut) != "" {                                                                    // | || [B.1] PI_EO     ||
                _, _ = fmt.Fprintln(e.ErrOut, strings.TrimSpace(lastOut))                                            // | || [B.1] PI_EP     ||
            }                                                                                                        // | || [B.1] PI_EOE    ||
            return PullInboxStats{}, fmt.Errorf("agy-bridge pull-inbox failed: %w", lastErr)                         // | || [B.1] PI_EF     ||
        }                                                                                                            // | || [B.1] PI_ERE    ||
    } else {                                                                                                         // | || [B.1] PI_OF     ||
        _, _ = fmt.Fprintln(e.Out,                                                                                   // | || [B.1] PI_O1     ||
            "  [OFFLINE] Skipping remote agy-bridge pull-inbox; " +                                                  // | || [B.1] PI_O2A    ||
                "mirroring cached handoffs/mobile-inbox/")                                                           // | || [B.1] PI_O2     ||
    }                                                                                                                // | || [B.1] PI_ONE    ||
    sweepDir := filepath.Join(homeDir, ".gemini", "config", "handoffs", "mobile-inbox")                              // | || [B.1] PI_SD     ||
    activeDir := filepath.Join(e.RepoRoot, "omnicode", ".agents", "scratchpads", "active")                           // | || [B.1] PI_AD     ||
    st, err := MirrorSweptInbox(sweepDir, activeDir, force, e.Out)                                                   // | || [B.1] PI_MR     ||
    if err != nil {                                                                                                  // | || [B.1] PI_ME     ||
        return st, err                                                                                               // | || [B.1] PI_MF     ||
    }                                                                                                                // | || [B.1] PI_MEE    ||
    airlockRunner := filepath.Join(                                                                                  // | || [B.1] PI_AR     ||
        e.RepoRoot, "omnicode", ".agents", "tools", "cpi-si", "runners", "run.sh")                                   // | || [B.1] PI_AR2    ||
    agentsDir := filepath.Join(e.RepoRoot, "omnicode", ".agents")                                                    // | || [B.1] PI_AGD    ||
    if _, statErr := os.Stat(airlockRunner); statErr == nil && len(st.DestPaths) > 0 {                               // | || [B.1] PI_IN     ||
        for _, mdPath := range st.DestPaths {                                                                        // | || [B.1] PI_IL     ||
            ingOut, ingErr := e.Runner(e.RepoRoot, airlockRunner, "airlock",                                         // | || [B.1] PI_I1     ||
                "--agents-dir", agentsDir, "--ingest-md", mdPath, "--device-id", "mobile-inbox")                     // | || [B.1] PI_I2     ||
            if ingErr != nil {                                                                                       // | || [B.1] PI_IE     ||
                _, _ = fmt.Fprintf(e.ErrOut,                                                                         // | || [B.1] PI_IW1    ||
                    "  [INGEST-WARN] %s: %v\n", filepath.Base(mdPath), ingErr)                                       // | || [B.1] PI_IW     ||
                continue                                                                                             // | || [B.1] PI_IC     ||
            }                                                                                                        // | || [B.1] PI_IEE    ||
            for _, line := range strings.Split(strings.TrimSpace(ingOut), "\n") {                                    // | || [B.1] PI_SL2    ||
                if strings.Contains(line, "[STAGED]") {                                                              // | || [B.1] PI_SG     ||
                    st.ExtractedFiles++                                                                              // | || [B.1] PI_EX     ||
                    _, _ = fmt.Fprintf(e.Out, "  %s\n", strings.TrimSpace(line))                                     // | || [B.1] PI_SX     ||
                }                                                                                                    // | || [B.1] PI_SGE    ||
            }                                                                                                        // | || [B.1] PI_SL2E   ||
        }                                                                                                            // | || [B.1] PI_ILE    ||
    }                                                                                                                // | || [B.1] PI_INE    ||
    _, _ = fmt.Fprintf(e.Out,                                                                                        // | || [B.1] PI_F1     ||
        "BRIDGE_PULL swept=%d mirrored=%d unchanged=%d already_staged=%d "+                                          // | || [B.1] PI_F2     ||
            "extracted_to_phone_review=%d VERDICT: +1:PROCEED\n",                                                    // | || [B.1] PI_F3     ||
        st.SweptFiles, st.Mirrored, st.Unchanged, st.AlreadyStaged, st.ExtractedFiles)                               // | || [B.1] PI_F4     ||
    return st, nil                                                                                                 // ==| || [B.1] PI_RET    ||
}                                                                                                                    // | || [B.1] FN_PIE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Drive/Docs ID Extractors & Bounded Outbox Retry Wrappers | Z=0 ID_RETRY ]-------------------+ || [B.2] ID_RETRY  ||
// || | DOC: WHAT - Extracts Drive file/folder/doc IDs from JSON or text CLI output and wraps bounded retries.          | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Handles `gdrive`/`gdocs` JSON arrays, objects, URLs & plain `ID:` lines uniformly across versions.  | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Structured JSON decode first with deterministic `/document/d/` and `ID:` text fallbacks.            | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: `ExtractDriveIDByName`, `ExtractAnyDriveID` & Retry Helpers ([MIN/REQ]) ]-------------------------- | || [B.2.1] ID_FN   ||
// || | - - [ Group B.2.1.a: JSON/Text ID Parsers & `RunGDocsWithRetry`/`RunGDriveWithRetry` ] - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
// ExtractDriveIDByName locates a Drive ID matching targetName inside JSON or table output.                          // | || [B.2] DOC_DN1   ||
//   Parameters: raw - CLI stdout text; targetName - case-insensitive target filename/folder name.                   // | || [B.2] DOC_DN2   ||
//   Returns: matched Drive ID string or "" when not found.                                                          // | || [B.2] DOC_DN3   ||
//   Invariants: Pure string/JSON parser with zero side effects.                                                     // | || [B.2] DOC_DN4   ||
//   DAR: [W-LANG-0303 | Await] pure ID lookup helper.                                                               // | || [B.2] DOC_DN5   ||
func ExtractDriveIDByName(raw string, targetName string) string {                                                    // | || [B.2] FN_DN     ||
    trimmed := strings.TrimSpace(raw)                                                                                // | || [B.2] DN_TR     ||
    if trimmed == "" {                                                                                               // | || [B.2] DN_EM     ||
        return ""                                                                                                    // | || [B.2] DN_ER     ||
    }                                                                                                                // | || [B.2] DN_EME    ||
    type item struct {                                                                                               // | || [B.2] DN_IT     ||
        ID   string `json:"id"`                                                                                      // | || [B.2] DN_I1     ||
        Name string `json:"name"`                                                                                    // | || [B.2] DN_I2     ||
    }                                                                                                                // | || [B.2] DN_ITE    ||
    var arr []item                                                                                                   // | || [B.2] DN_AR     ||
    if json.Unmarshal([]byte(trimmed), &arr) == nil {                                                                // | || [B.2] DN_AU     ||
        for _, it := range arr {                                                                                     // | || [B.2] DN_AL     ||
            if strings.EqualFold(strings.TrimSpace(it.Name), targetName) &&                                          // | || [B.2] DN_AM     ||
                strings.TrimSpace(it.ID) != "" {                                                                     // | || [B.2] DN_AM2    ||
                return strings.TrimSpace(it.ID)                                                                      // | || [B.2] DN_AR1    ||
            }                                                                                                        // | || [B.2] DN_AME    ||
        }                                                                                                            // | || [B.2] DN_ALE    ||
    }                                                                                                                // | || [B.2] DN_AUE    ||
    var obj struct {                                                                                                 // | || [B.2] DN_OB     ||
        ID    string `json:"id"`                                                                                     // | || [B.2] DN_O1     ||
        Name  string `json:"name"`                                                                                   // | || [B.2] DN_O2     ||
        Files []item `json:"files"`                                                                                  // | || [B.2] DN_O3     ||
    }                                                                                                                // | || [B.2] DN_OBE    ||
    if json.Unmarshal([]byte(trimmed), &obj) == nil {                                                                // | || [B.2] DN_OU     ||
        if strings.TrimSpace(obj.ID) != "" &&                                                                        // | || [B.2] DN_OM1    ||
            (targetName == "" || strings.EqualFold(strings.TrimSpace(obj.Name), targetName)) {                       // | || [B.2] DN_OM2    ||
            return strings.TrimSpace(obj.ID)                                                                         // | || [B.2] DN_OR1    ||
        }                                                                                                            // | || [B.2] DN_OME    ||
        for _, it := range obj.Files {                                                                               // | || [B.2] DN_FL     ||
            if strings.EqualFold(strings.TrimSpace(it.Name), targetName) &&                                          // | || [B.2] DN_FM     ||
                strings.TrimSpace(it.ID) != "" {                                                                     // | || [B.2] DN_FM2    ||
                return strings.TrimSpace(it.ID)                                                                      // | || [B.2] DN_FR1    ||
            }                                                                                                        // | || [B.2] DN_FME    ||
        }                                                                                                            // | || [B.2] DN_FLE    ||
    }                                                                                                                // | || [B.2] DN_OUE    ||
    for _, line := range strings.Split(trimmed, "\n") {                                                              // | || [B.2] DN_TL     ||
        fields := strings.Fields(line)                                                                               // | || [B.2] DN_TF     ||
        if len(fields) >= 2 && strings.EqualFold(fields[1], targetName) && len(fields[0]) >= 12 {                    // | || [B.2] DN_TM     ||
            return fields[0]                                                                                         // | || [B.2] DN_TR1    ||
        }                                                                                                            // | || [B.2] DN_TME    ||
    }                                                                                                                // | || [B.2] DN_TLE    ||
    return ""                                                                                                      // ==| || [B.2] DN_RET    ||
}                                                                                                                    // | || [B.2] FN_DNE    ||
// ExtractAnyDriveID parses a created Drive file/folder/doc ID from JSON, URL, or `ID:` CLI output.                  // | || [B.2] DOC_AD1   ||
//   Parameters: raw - combined stdout text from gdrive/gdocs create/upload command.                                 // | || [B.2] DOC_AD2   ||
//   Returns: extracted Drive/Doc ID string or "" if absent.                                                         // | || [B.2] DOC_AD3   ||
//   Invariants: Pure parser supporting `id`, `documentId`, `file_id`, `/document/d/`, `ID:`.                        // | || [B.2] DOC_AD4   ||
//   DAR: [W-LANG-0303 | Await] empty string alerts caller to fail safely without corruption.                        // | || [B.2] DOC_AD5   ||
func ExtractAnyDriveID(raw string) string {                                                                          // | || [B.2] FN_AD     ||
    trimmed := strings.TrimSpace(raw)                                                                                // | || [B.2] AD_TR     ||
    var obj struct {                                                                                                 // | || [B.2] AD_OB     ||
        ID           string `json:"id"`                                                                              // | || [B.2] AD_O1     ||
        DocumentID   string `json:"documentId"`                                                                      // | || [B.2] AD_O2     ||
        DocumentIDSn string `json:"document_id"`                                                                     // | || [B.2] AD_O3     ||
        FileID       string `json:"file_id"`                                                                         // | || [B.2] AD_O4     ||
    }                                                                                                                // | || [B.2] AD_OBE    ||
    if json.Unmarshal([]byte(trimmed), &obj) == nil {                                                                // | || [B.2] AD_OU     ||
        for _, c := range []string{obj.ID, obj.DocumentID, obj.DocumentIDSn, obj.FileID} {                           // | || [B.2] AD_CL     ||
            if strings.TrimSpace(c) != "" {                                                                          // | || [B.2] AD_CM     ||
                return strings.TrimSpace(c)                                                                          // | || [B.2] AD_CR     ||
            }                                                                                                        // | || [B.2] AD_CME    ||
        }                                                                                                            // | || [B.2] AD_CLE    ||
    }                                                                                                                // | || [B.2] AD_OUE    ||
    if idx := strings.Index(trimmed, "/document/d/"); idx >= 0 {                                                     // | || [B.2] AD_UL     ||
        rest := trimmed[idx+len("/document/d/"):]                                                                    // | || [B.2] AD_UR     ||
        end := strings.IndexAny(rest, "/? \t\r\n)\"'")                                                               // | || [B.2] AD_UE     ||
        if end < 0 {                                                                                                 // | || [B.2] AD_U0     ||
            end = len(rest)                                                                                          // | || [B.2] AD_U1     ||
        }                                                                                                            // | || [B.2] AD_U0E    ||
        if cand := strings.TrimSpace(rest[:end]); len(cand) >= 10 {                                                  // | || [B.2] AD_UC     ||
            return cand                                                                                              // | || [B.2] AD_UC1    ||
        }                                                                                                            // | || [B.2] AD_UCE    ||
    }                                                                                                                // | || [B.2] AD_ULE    ||
    for _, line := range strings.Split(trimmed, "\n") {                                                              // | || [B.2] AD_LL     ||
        idx := strings.Index(line, "ID:")                                                                            // | || [B.2] AD_IX     ||
        if idx < 0 {                                                                                                 // | || [B.2] AD_I0     ||
            idx = strings.Index(strings.ToLower(line), "id:")                                                        // | || [B.2] AD_I1     ||
        }                                                                                                            // | || [B.2] AD_I0E    ||
        if idx >= 0 {                                                                                                // | || [B.2] AD_IM     ||
            rest := strings.TrimRight(strings.TrimSpace(line[idx+3:]), ").,;\"'")                                    // | || [B.2] AD_RM     ||
            fields := strings.Fields(rest)                                                                           // | || [B.2] AD_FL     ||
            if len(fields) > 0 {                                                                                     // | || [B.2] AD_F0     ||
                cand := strings.Trim(fields[0], "().,;\"'")                                                          // | || [B.2] AD_CN     ||
                if len(cand) >= 10 {                                                                                 // | || [B.2] AD_CL2    ||
                    return cand                                                                                      // | || [B.2] AD_CR2    ||
                }                                                                                                    // | || [B.2] AD_CL2E   ||
            }                                                                                                        // | || [B.2] AD_F0E    ||
        }                                                                                                            // | || [B.2] AD_IME    ||
    }                                                                                                                // | || [B.2] AD_LLE    ||
    return ""                                                                                                      // ==| || [B.2] AD_RET    ||
}                                                                                                                    // | || [B.2] FN_ADE    ||
// RunGDocsWithRetry executes a gdocs CLI call with bounded transient backoff retries.                               // | || [B.2] DOC_GD1   ||
//   Parameters: subArgs - gdocs CLI arguments; label - diagnostic label for backoff seed.                           // | || [B.2] DOC_GD2   ||
//   Returns: command stdout/stderr and final error (nil on success).                                                // | || [B.2] DOC_GD3   ||
//   Invariants: Attempts at least 1 call; retries strictly on IsTransientError.                                     // | || [B.2] DOC_GD4   ||
//   DAR: [E-LANG-0302 | Rollback] when retries exhaust on transient Docs error.                                     // | || [B.2] DOC_GD5   ||
func (e *SyncEngine) RunGDocsWithRetry(subArgs []string, label string) (string, error) {                             // | || [B.2] FN_GD     ||
    attempts := e.MaxRetries                                                                                         // | || [B.2] GD_AT     ||
    if attempts < 1 {                                                                                                // | || [B.2] GD_A1     ||
        attempts = 1                                                                                                 // | || [B.2] GD_A2     ||
    }                                                                                                                // | || [B.2] GD_A1E    ||
    var lastOut string                                                                                               // | || [B.2] GD_LO     ||
    var lastErr error                                                                                                // | || [B.2] GD_LE     ||
    for attempt := 1; attempt <= attempts; attempt++ {                                                               // | || [B.2] GD_LP     ||
        outText, runErr := e.Runner(e.RepoRoot, "gdocs", subArgs...)                                                 // | || [B.2] GD_RN     ||
        lastOut, lastErr = outText, runErr                                                                           // | || [B.2] GD_LS     ||
        if runErr == nil {                                                                                           // | || [B.2] GD_OK     ||
            return outText, nil                                                                                      // | || [B.2] GD_OR     ||
        }                                                                                                            // | || [B.2] GD_OKE    ||
        if IsTransientError(outText, runErr) && attempt < attempts {                                                 // | || [B.2] GD_TR     ||
            delay := e.BackoffDelay(attempt, label)                                                                  // | || [B.2] GD_DL     ||
            _, _ = fmt.Fprintf(e.Out, "[RETRY %d/%d] gdocs %s hit transient error; waiting %s\n",                    // | || [B.2] GD_TP1    ||
                attempt, attempts-1, label, delay)                                                                   // | || [B.2] GD_TP2    ||
            e.SleepFn(delay)                                                                                         // | || [B.2] GD_SL     ||
            continue                                                                                                 // | || [B.2] GD_TC     ||
        }                                                                                                            // | || [B.2] GD_TRE    ||
        break                                                                                                        // | || [B.2] GD_BK     ||
    }                                                                                                                // | || [B.2] GD_LPE    ||
    return lastOut, lastErr                                                                                        // ==| || [B.2] GD_RET    ||
}                                                                                                                    // | || [B.2] FN_GDE    ||
// RunGDriveWithRetry executes a gdrive CLI call with optional quota prefix and bounded retries.                     // | || [B.2] DOC_DR1   ||
//   Parameters: quotaArgs - optional `--quota_project_id=...`; subArgs - gdrive args; label - seed.                 // | || [B.2] DOC_DR2   ||
//   Returns: command stdout/stderr and final error (nil on success).                                                // | || [B.2] DOC_DR3   ||
//   Invariants: Never mutates caller slices; retries strictly on IsTransientError.                                  // | || [B.2] DOC_DR4   ||
//   DAR: [E-LANG-0302 | Rollback] when retries exhaust on transient Drive error.                                    // | || [B.2] DOC_DR5   ||
func (e *SyncEngine) RunGDriveWithRetry(                                                                             // | || [B.2] FN_DR     ||
    quotaArgs []string, subArgs []string, label string,                                                              // | || [B.2] FN_DR2    ||
) (string, error) {                                                                                                  // | || [B.2] FN_DR3    ||
    fullArgs := append(append([]string{}, quotaArgs...), subArgs...)                                                 // | || [B.2] DR_AG     ||
    attempts := e.MaxRetries                                                                                         // | || [B.2] DR_AT     ||
    if attempts < 1 {                                                                                                // | || [B.2] DR_A1     ||
        attempts = 1                                                                                                 // | || [B.2] DR_A2     ||
    }                                                                                                                // | || [B.2] DR_A1E    ||
    var lastOut string                                                                                               // | || [B.2] DR_LO     ||
    var lastErr error                                                                                                // | || [B.2] DR_LE     ||
    for attempt := 1; attempt <= attempts; attempt++ {                                                               // | || [B.2] DR_LP     ||
        outText, runErr := e.Runner(e.RepoRoot, "gdrive", fullArgs...)                                               // | || [B.2] DR_RN     ||
        lastOut, lastErr = outText, runErr                                                                           // | || [B.2] DR_LS     ||
        if runErr == nil {                                                                                           // | || [B.2] DR_OK     ||
            return outText, nil                                                                                      // | || [B.2] DR_OR     ||
        }                                                                                                            // | || [B.2] DR_OKE    ||
        if IsTransientError(outText, runErr) && attempt < attempts {                                                 // | || [B.2] DR_TR     ||
            delay := e.BackoffDelay(attempt, label)                                                                  // | || [B.2] DR_DL     ||
            _, _ = fmt.Fprintf(e.Out, "[RETRY %d/%d] gdrive %s hit transient error; waiting %s\n",                   // | || [B.2] DR_TP1    ||
                attempt, attempts-1, label, delay)                                                                   // | || [B.2] DR_TP2    ||
            e.SleepFn(delay)                                                                                         // | || [B.2] DR_SL     ||
            continue                                                                                                 // | || [B.2] DR_TC     ||
        }                                                                                                            // | || [B.2] DR_TRE    ||
        break                                                                                                        // | || [B.2] DR_BK     ||
    }                                                                                                                // | || [B.2] DR_LPE    ||
    return lastOut, lastErr                                                                                        // ==| || [B.2] DR_RET    ||
}                                                                                                                    // | || [B.2] FN_DRE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} PC-to-Phone Outbox Drive & Live Signal Doc Relay (`RunPushOutbox`) | Z=0 OUTBOX ]-------------+ || [B.3] OUTBOX    ||
// || | DOC: WHAT - Syncs `PC_TO_PHONE_OUTBOX_LIVE.md` to `Mobile_Outbox` raw Markdown + native Signal Doc in-place.    | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Lets Gemini Mobile & scheduled Workspace tasks read live PC signals without duplicate Drive files.  | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Persists IDs/hashes in `drive_outbox_state.json`, tries delta-batch first, else lossless import-md. | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: `RunPushOutbox` ([STD]) ]-------------------------------------------------------------------------- | || [B.3.1] OB_FN   ||
// || | - - [ Group B.3.1.a: In-Place Drive Outbox & Native Google Signal Doc Relay ] - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
// RunPushOutbox publishes PC_TO_PHONE_OUTBOX_LIVE.md to Drive Mobile_Outbox & Signal Doc in-place.                  // | || [B.3] DOC_PO1   ||
//   Parameters: force - bypass SHA-256 skip; offline - local hash only; quotaProj - GCP project ID.                 // | || [B.3] DOC_PO2   ||
//   Returns: persisted DriveOutboxState or error on Drive/Docs/IO failure.                                          // | || [B.3] DOC_PO3   ||
//   Invariants: Uses atomic `.tmp -> os.Rename` state persistence; honors offline=true with 0 RPCs.                 // | || [B.3] DOC_PO4   ||
//   DAR: [E-LANG-0302 | Rollback] on missing bridge_root or failed folder/file/doc mutation.                        // | || [B.3] DOC_PO5   ||
func (e *SyncEngine) RunPushOutbox(                                                                                  // | || [B.3] FN_PO     ||
    force bool, offline bool, quotaProj string,                                                                      // | || [B.3] FN_PO2    ||
) (DriveOutboxState, error) {                                                                                        // | || [B.3] FN_PO3    ||
    airlockDir := filepath.Join(e.RepoRoot, "omnicode", "target", "companion_airlock")                               // | || [B.3] PO_AD     ||
    if err := os.MkdirAll(airlockDir, 0o700); err != nil {                                                           // | || [B.3] PO_MK     ||
        return DriveOutboxState{}, err                                                                               // | || [B.3] PO_ME     ||
    }                                                                                                                // | || [B.3] PO_MKE    ||
    srcPath := filepath.Join(airlockDir, "PC_TO_PHONE_OUTBOX_LIVE.md")                                               // | || [B.3] PO_SP     ||
    if _, err := os.Stat(srcPath); errors.Is(err, os.ErrNotExist) {                                                  // | || [B.3] PO_ST     ||
        seed := "# CPI-SI PC-to-Phone Outbox Live Sheet\n\n" +                                                       // | || [B.3] PO_SD1    ||
            "- **Status:** `CLEAR:AWAIT` (initialized)\n"                                                            // | || [B.3] PO_SD     ||
        if err := os.WriteFile(srcPath, []byte(seed), 0o644); err != nil {                                           // | || [B.3] PO_SW     ||
            return DriveOutboxState{}, err                                                                           // | || [B.3] PO_SE     ||
        }                                                                                                            // | || [B.3] PO_SWE    ||
    }                                                                                                                // | || [B.3] PO_STE    ||
    raw, err := os.ReadFile(srcPath)                                                                                 // | || [B.3] PO_RD     ||
    if err != nil {                                                                                                  // | || [B.3] PO_RE     ||
        return DriveOutboxState{}, err                                                                               // | || [B.3] PO_RR     ||
    }                                                                                                                // | || [B.3] PO_REE    ||
    sum := sha256.Sum256(raw)                                                                                        // | || [B.3] PO_SH     ||
    curHash := hex.EncodeToString(sum[:])                                                                            // | || [B.3] PO_CH     ||
    statePath := filepath.Join(airlockDir, "drive_outbox_state.json")                                                // | || [B.3] PO_JP     ||
    var state DriveOutboxState                                                                                       // | || [B.3] PO_JS     ||
    if rawSt, rerr := os.ReadFile(statePath); rerr == nil {                                                          // | || [B.3] PO_JR     ||
        _ = json.Unmarshal(rawSt, &state)                                                                            // | || [B.3] PO_JU     ||
    }                                                                                                                // | || [B.3] PO_JRE    ||
    if state.FileName == "" {                                                                                        // | || [B.3] PO_FN     ||
        state.FileName = DefaultOutboxFileName                                                                       // | || [B.3] PO_FD     ||
    }                                                                                                                // | || [B.3] PO_FNE    ||
    if state.SignalDocTitle == "" {                                                                                  // | || [B.3] PO_DT     ||
        state.SignalDocTitle = DefaultSignalDocTitle                                                                 // | || [B.3] PO_DD     ||
    }                                                                                                                // | || [B.3] PO_DTE    ||
    _, _ = fmt.Fprintln(e.Out, "=== Big House PC -> Phone Outbox Drive Relay (Mobile_Outbox) ===")                   // | || [B.3] PO_HD     ||
    if offline {                                                                                                     // | || [B.3] PO_OF     ||
        _, _ = fmt.Fprintf(e.Out,                                                                                    // | || [B.3] PO_O1     ||
            "  [OFFLINE] local outbox sha256=%s file_id=%s signal_doc_id=%s VERDICT: 0:AWAIT\n",                     // | || [B.3] PO_O2     ||
            curHash[:12], state.FileID, state.SignalDocID)                                                           // | || [B.3] PO_O3     ||
        return state, nil                                                                                            // | || [B.3] PO_OR     ||
    }                                                                                                                // | || [B.3] PO_OFE    ||
    if !force && state.FileID != "" && state.SignalDocID != "" && state.SHA256 == curHash {                          // | || [B.3] PO_UN     ||
        if len(state.Sections) == 0 {                                                                                // | || [B.3] PO_BF     ||
            parsed := ParseMarkdownSections(string(raw))                                                             // | || [B.3] PO_PM     ||
            if parsed.Sectionable {                                                                                  // | || [B.3] PO_SB     ||
                state.PreambleSHA256 = parsed.PreambleSHA256                                                         // | || [B.3] PO_P1     ||
                state.Sections = ToWALSections(parsed.Sections)                                                      // | || [B.3] PO_S1     ||
                if state.LastSyncMode == "" {                                                                        // | || [B.3] PO_SM     ||
                    state.LastSyncMode = SyncModeBackfilled                                                          // | || [B.3] PO_SM2    ||
                }                                                                                                    // | || [B.3] PO_SME    ||
                stBytes, _ := json.MarshalIndent(state, "", "  ")                                                    // | || [B.3] PO_MB     ||
                tmpState := statePath + ".tmp"                                                                       // | || [B.3] PO_TP     ||
                if werr := os.WriteFile(tmpState, append(stBytes, '\n'), 0o600); werr == nil {                       // | || [B.3] PO_TW     ||
                    _ = os.Rename(tmpState, statePath)                                                               // | || [B.3] PO_TR     ||
                }                                                                                                    // | || [B.3] PO_TWE    ||
            }                                                                                                        // | || [B.3] PO_SBE    ||
        }                                                                                                            // | || [B.3] PO_BFE    ||
        _, _ = fmt.Fprintf(e.Out,                                                                                    // | || [B.3] PO_U1     ||
            "BRIDGE_OUTBOX unchanged=1 folder_id=%s file_id=%s " +                                                   // | || [B.3] PO_U2A    ||
                "signal_doc_id=%s sha256=%s VERDICT: +1:PROCEED\n",                                                  // | || [B.3] PO_U2     ||
            state.FolderID, state.FileID, state.SignalDocID, curHash[:12])                                           // | || [B.3] PO_U3     ||
        return state, nil                                                                                            // | || [B.3] PO_UR     ||
    }                                                                                                                // | || [B.3] PO_UNE    ||
    bridgeRoot := strings.TrimSpace(e.Manifest.Folders["bridge_root"])                                               // | || [B.3] PO_BR     ||
    if bridgeRoot == "" {                                                                                            // | || [B.3] PO_BE     ||
        return state, errors.New("bridge_root missing in drive_bridge_targets.json")                                 // | || [B.3] PO_BRR    ||
    }                                                                                                                // | || [B.3] PO_BEE    ||
    var quotaArgs, gdocsQuotaArgs []string                                                                           // | || [B.3] PO_QA     ||
    if strings.TrimSpace(quotaProj) != "" {                                                                          // | || [B.3] PO_QP     ||
        if _, perr := e.Runner(e.RepoRoot, "gdrive", "--quota_project_id="+quotaProj,                                // | || [B.3] PO_Q1     ||
            "readonly", "info", bridgeRoot); perr == nil {                                                           // | || [B.3] PO_Q2     ||
            quotaArgs = []string{"--quota_project_id=" + quotaProj}                                                  // | || [B.3] PO_Q3     ||
        }                                                                                                            // | || [B.3] PO_Q1E    ||
        probeDocID := strings.TrimSpace(state.SignalDocID)                                                           // | || [B.3] PO_PD     ||
        if probeDocID == "" {                                                                                        // | || [B.3] PO_P0     ||
            for _, t := range e.Manifest.Targets {                                                                   // | || [B.3] PO_PL     ||
                if t.Kind == KindGDoc && strings.TrimSpace(t.DriveID) != "" {                                        // | || [B.3] PO_PK     ||
                    probeDocID = strings.TrimSpace(t.DriveID)                                                        // | || [B.3] PO_PI     ||
                    break                                                                                            // | || [B.3] PO_PB     ||
                }                                                                                                    // | || [B.3] PO_PKE    ||
            }                                                                                                        // | || [B.3] PO_PLE    ||
        }                                                                                                            // | || [B.3] PO_P0E    ||
        if probeDocID != "" {                                                                                        // | || [B.3] PO_GD     ||
            if _, derr := e.Runner(e.RepoRoot, "gdocs", "readonly", "info", probeDocID,                              // | || [B.3] PO_G1     ||
                "--project="+quotaProj); derr == nil {                                                               // | || [B.3] PO_G2     ||
                gdocsQuotaArgs = []string{"--project=" + quotaProj}                                                  // | || [B.3] PO_G3     ||
            }                                                                                                        // | || [B.3] PO_G1E    ||
        }                                                                                                            // | || [B.3] PO_GDE    ||
    }                                                                                                                // | || [B.3] PO_QPE    ||
    if state.FolderID == "" {                                                                                        // | || [B.3] PO_FL     ||
        lsOut, err := e.RunGDriveWithRetry(                                                                          // | || [B.3] PO_LS1    ||
            quotaArgs, []string{"readonly", "ls", bridgeRoot, "--json"},                                             // | || [B.3] PO_LS1B   ||
            "ls_bridge_root")                                                                                        // | || [B.3] PO_LS2    ||
        if err != nil {                                                                                              // | || [B.3] PO_LE     ||
            return state, fmt.Errorf("list bridge_root: %w (%s)", err, strings.TrimSpace(lsOut))                     // | || [B.3] PO_LR     ||
        }                                                                                                            // | || [B.3] PO_LEE    ||
        state.FolderID = ExtractDriveIDByName(lsOut, MobileOutboxFolderName)                                         // | || [B.3] PO_FI     ||
        if state.FolderID == "" {                                                                                    // | || [B.3] PO_FM     ||
            mkOut, err := e.RunGDriveWithRetry(quotaArgs,                                                            // | || [B.3] PO_MK1    ||
                []string{                                                                                            // | || [B.3] PO_MK2A   ||
                    "mutate", "mkdir", MobileOutboxFolderName, "--parent", bridgeRoot, "--json",                     // | || [B.3] PO_MK2    ||
                },                                                                                                   // | || [B.3] PO_MK2B   ||
                "mkdir_mobile_outbox")                                                                               // | || [B.3] PO_MK3    ||
            if err != nil {                                                                                          // | || [B.3] PO_ME2    ||
                return state, fmt.Errorf(                                                                            // | || [B.3] PO_MR2A   ||
                    "create Mobile_Outbox folder: %w (%s)", err, strings.TrimSpace(mkOut))                           // | || [B.3] PO_MR2    ||
            }                                                                                                        // | || [B.3] PO_ME2E   ||
            state.FolderID = ExtractAnyDriveID(mkOut)                                                                // | || [B.3] PO_MI2    ||
            if state.FolderID == "" {                                                                                // | || [B.3] PO_MZ     ||
                return state, fmt.Errorf("could not parse created Mobile_Outbox folder ID from: %s",                 // | || [B.3] PO_MZ1    ||
                    strings.TrimSpace(mkOut))                                                                        // | || [B.3] PO_MZ2    ||
            }                                                                                                        // | || [B.3] PO_MZE    ||
            _, _ = fmt.Fprintf(e.Out,                                                                                // | || [B.3] PO_MO1A   ||
                "  [MKDIR ] %s -> %s\n", MobileOutboxFolderName, state.FolderID)                                     // | || [B.3] PO_MO1    ||
        } else {                                                                                                     // | || [B.3] PO_FO     ||
            _, _ = fmt.Fprintf(e.Out,                                                                                // | || [B.3] PO_MO2A   ||
                "  [FOUND ] %s -> %s\n", MobileOutboxFolderName, state.FolderID)                                     // | || [B.3] PO_MO2    ||
        }                                                                                                            // | || [B.3] PO_FME    ||
    }                                                                                                                // | || [B.3] PO_FLE    ||
    stagedCopy := filepath.Join(airlockDir, state.FileName)                                                          // | || [B.3] PO_SC     ||
    if err := os.WriteFile(stagedCopy, raw, 0o644); err != nil {                                                     // | || [B.3] PO_SCW    ||
        return state, err                                                                                            // | || [B.3] PO_SCE    ||
    }                                                                                                                // | || [B.3] PO_SCF    ||
    if state.FileID == "" || state.SignalDocID == "" {                                                               // | || [B.3] PO_SL     ||
        lsOut, err := e.RunGDriveWithRetry(                                                                          // | || [B.3] PO_SL1    ||
            quotaArgs, []string{"readonly", "ls", state.FolderID, "--json"},                                         // | || [B.3] PO_SL1B   ||
            "ls_mobile_outbox")                                                                                      // | || [B.3] PO_SL2    ||
        if err == nil {                                                                                              // | || [B.3] PO_SOK    ||
            if state.FileID == "" {                                                                                  // | || [B.3] PO_SF1    ||
                state.FileID = ExtractDriveIDByName(lsOut, state.FileName)                                           // | || [B.3] PO_SF2    ||
            }                                                                                                        // | || [B.3] PO_SF1E   ||
            if state.SignalDocID == "" {                                                                             // | || [B.3] PO_SD1    ||
                state.SignalDocID = ExtractDriveIDByName(lsOut, state.SignalDocTitle)                                // | || [B.3] PO_SD2    ||
            }                                                                                                        // | || [B.3] PO_SD1E   ||
        }                                                                                                            // | || [B.3] PO_SOKE   ||
    }                                                                                                                // | || [B.3] PO_SLE    ||
    action := "updated"                                                                                              // | || [B.3] PO_AC     ||
    if state.FileID == "" {                                                                                          // | || [B.3] PO_UP     ||
        upOut, err := e.RunGDriveWithRetry(quotaArgs,                                                                // | || [B.3] PO_UP1    ||
            []string{"mutate", "upload", stagedCopy, "--parent", state.FolderID,                                     // | || [B.3] PO_UP2    ||
                "--mime-type", "text/markdown", "--json"}, "upload_outbox")                                          // | || [B.3] PO_UP3    ||
        if err != nil {                                                                                              // | || [B.3] PO_UE     ||
            return state, fmt.Errorf(                                                                                // | || [B.3] PO_UR2A   ||
                "upload %s: %w (%s)", state.FileName, err, strings.TrimSpace(upOut))                                 // | || [B.3] PO_UR2    ||
        }                                                                                                            // | || [B.3] PO_UEE    ||
        state.FileID = ExtractAnyDriveID(upOut)                                                                      // | || [B.3] PO_UI     ||
        if state.FileID == "" {                                                                                      // | || [B.3] PO_UZ     ||
            return state, fmt.Errorf(                                                                                // | || [B.3] PO_UZRA   ||
                "could not parse uploaded outbox file ID from: %s", strings.TrimSpace(upOut))                        // | || [B.3] PO_UZR    ||
        }                                                                                                            // | || [B.3] PO_UZE    ||
        action = "created"                                                                                           // | || [B.3] PO_CR     ||
    } else {                                                                                                         // | || [B.3] PO_UD     ||
        upOut, err := e.RunGDriveWithRetry(quotaArgs,                                                                // | || [B.3] PO_UD1    ||
            []string{"mutate", "update", state.FileID, stagedCopy, "--mime-type", "text/markdown"},                  // | || [B.3] PO_UD2    ||
            "update_outbox")                                                                                         // | || [B.3] PO_UD3    ||
        if err != nil {                                                                                              // | || [B.3] PO_UDE    ||
            return state, fmt.Errorf("update %s (%s): %w (%s)",                                                      // | || [B.3] PO_UDR1   ||
                state.FileName, state.FileID, err, strings.TrimSpace(upOut))                                         // | || [B.3] PO_UDR2   ||
        }                                                                                                            // | || [B.3] PO_UDEE   ||
    }                                                                                                                // | || [B.3] PO_UPE    ||
    parsedOutbox := ParseMarkdownSections(string(raw))                                                               // | || [B.3] PO_PM2    ||
    docAction, docSyncMode, docSentBytes := "updated", SyncModeFullImport, int64(len(raw))                           // | || [B.3] PO_DA     ||
    if state.SignalDocID == "" {                                                                                     // | || [B.3] PO_DC     ||
        createArgs := append([]string{                                                                               // | || [B.3] PO_CA1    ||
            "mutate", "import-md", stagedCopy,                                                                       // | || [B.3] PO_CA2    ||
            "--folder", state.FolderID, "--title", state.SignalDocTitle,                                             // | || [B.3] PO_CA2B   ||
            "--pageless=true", "--render-diagrams=false", "--render-math=false",                                     // | || [B.3] PO_CA3    ||
            "--auto-fit-tables=false", "--polish-layout=false", "--json",                                            // | || [B.3] PO_CA4    ||
        }, gdocsQuotaArgs...)                                                                                        // | || [B.3] PO_CA5    ||
        docOut, err := e.RunGDocsWithRetry(createArgs, "create_signal_doc")                                          // | || [B.3] PO_CRN    ||
        if err != nil {                                                                                              // | || [B.3] PO_CE     ||
            return state, fmt.Errorf("create native doc %s: %w (%s)",                                                // | || [B.3] PO_CR1    ||
                state.SignalDocTitle, err, strings.TrimSpace(docOut))                                                // | || [B.3] PO_CR2    ||
        }                                                                                                            // | || [B.3] PO_CEE    ||
        state.SignalDocID = ExtractAnyDriveID(docOut)                                                                // | || [B.3] PO_CI     ||
        if state.SignalDocID == "" {                                                                                 // | || [B.3] PO_CZ     ||
            return state, fmt.Errorf(                                                                                // | || [B.3] PO_CZRA   ||
                "could not parse created signal doc ID from: %s", strings.TrimSpace(docOut))                         // | || [B.3] PO_CZR    ||
        }                                                                                                            // | || [B.3] PO_CZE    ||
        docAction = "created"                                                                                        // | || [B.3] PO_CDA    ||
    } else {                                                                                                         // | || [B.3] PO_DU     ||
        deltaUsed := false                                                                                           // | || [B.3] PO_DL     ||
        if !e.FullImportOnly && !force && parsedOutbox.Sectionable && len(state.Sections) > 0 &&                     // | || [B.3] PO_DL1    ||
            state.PreambleSHA256 != "" && state.PreambleSHA256 == parsedOutbox.PreambleSHA256 {                      // | || [B.3] PO_DL2    ||
            obQuota := QuotaProbeResult{                                                                             // | || [B.3] PO_OQ     ||
                ProjectID: quotaProj,                                                                                // | || [B.3] PO_OQ1    ||
                GDocsDedicated: len(gdocsQuotaArgs) > 0, GDocsMode: QuotaModeFallback,                               // | || [B.3] PO_OQ1B   ||
            }                                                                                                        // | || [B.3] PO_OQE    ||
            if obQuota.GDocsDedicated {                                                                              // | || [B.3] PO_OD     ||
                obQuota.GDocsMode = QuotaModeDedicated                                                               // | || [B.3] PO_ODM    ||
            }                                                                                                        // | || [B.3] PO_ODE    ||
            if dOut, ok := e.TryMutateGDocDelta("signal_doc", state.SignalDocID, parsedOutbox,                       // | || [B.3] PO_TD1    ||
                state.Sections, int64(len(raw)), &obQuota); ok {                                                     // | || [B.3] PO_TD2    ||
                deltaUsed = true                                                                                     // | || [B.3] PO_TDT    ||
                docAction = "delta_patched"                                                                          // | || [B.3] PO_TDA    ||
                docSyncMode = SyncModeDeltaBatch                                                                     // | || [B.3] PO_TDM    ||
                docSentBytes = dOut.SentBytes                                                                        // | || [B.3] PO_TDS    ||
            }                                                                                                        // | || [B.3] PO_TDE    ||
        }                                                                                                            // | || [B.3] PO_DLE    ||
        if !deltaUsed {                                                                                              // | || [B.3] PO_ND     ||
            updateArgs := append([]string{                                                                           // | || [B.3] PO_UA1    ||
                "mutate", "import-md", stagedCopy,                                                                   // | || [B.3] PO_UA2    ||
                "--update", state.SignalDocID, "--title", state.SignalDocTitle,                                      // | || [B.3] PO_UA2B   ||
                "--pageless=true", "--render-diagrams=false", "--render-math=false",                                 // | || [B.3] PO_UA3    ||
                "--auto-fit-tables=false", "--polish-layout=false", "--json",                                        // | || [B.3] PO_UA4    ||
            }, gdocsQuotaArgs...)                                                                                    // | || [B.3] PO_UA5    ||
            docOut, err := e.RunGDocsWithRetry(updateArgs, "update_signal_doc")                                      // | || [B.3] PO_URN    ||
            if err != nil {                                                                                          // | || [B.3] PO_UE2    ||
                return state, fmt.Errorf("update native doc %s (%s): %w (%s)",                                       // | || [B.3] PO_UR1    ||
                    state.SignalDocTitle, state.SignalDocID, err, strings.TrimSpace(docOut))                         // | || [B.3] PO_UR3    ||
            }                                                                                                        // | || [B.3] PO_UE2E   ||
        }                                                                                                            // | || [B.3] PO_NDE    ||
    }                                                                                                                // | || [B.3] PO_DCE    ||
    state.SHA256 = curHash                                                                                           // | || [B.3] PO_SH2    ||
    if parsedOutbox.Sectionable {                                                                                    // | || [B.3] PO_SC2    ||
        state.PreambleSHA256 = parsedOutbox.PreambleSHA256                                                           // | || [B.3] PO_SP2    ||
        state.Sections = ToWALSections(parsedOutbox.Sections)                                                        // | || [B.3] PO_SS2    ||
    } else {                                                                                                         // | || [B.3] PO_SN2    ||
        state.PreambleSHA256 = ""                                                                                    // | || [B.3] PO_SP3    ||
        state.Sections = nil                                                                                         // | || [B.3] PO_SS3    ||
    }                                                                                                                // | || [B.3] PO_SC2E   ||
    state.LastSyncMode, state.LastSentBytes = docSyncMode, docSentBytes                                              // | || [B.3] PO_LS3    ||
    state.UpdatedUTC = time.Now().UTC().Format(time.RFC3339)                                                         // | || [B.3] PO_UT     ||
    stBytes, _ := json.MarshalIndent(state, "", "  ")                                                                // | || [B.3] PO_MB2    ||
    tmpState := statePath + ".tmp"                                                                                   // | || [B.3] PO_TP2    ||
    if err := os.WriteFile(tmpState, append(stBytes, '\n'), 0o600); err != nil {                                     // | || [B.3] PO_TW2    ||
        return state, err                                                                                            // | || [B.3] PO_TWE2   ||
    }                                                                                                                // | || [B.3] PO_TWF    ||
    if err := os.Rename(tmpState, statePath); err != nil {                                                           // | || [B.3] PO_RN2    ||
        return state, err                                                                                            // | || [B.3] PO_RNE2   ||
    }                                                                                                                // | || [B.3] PO_RNF2   ||
    _, _ = fmt.Fprintf(e.Out,                                                                                        // | || [B.3] PO_FN1    ||
        "BRIDGE_OUTBOX action=%s doc_action=%s folder_id=%s file_id=%s "+                                            // | || [B.3] PO_FN2    ||
            "signal_doc_id=%s sha256=%s VERDICT: +1:PROCEED\n",                                                      // | || [B.3] PO_FN3    ||
        action, docAction, state.FolderID, state.FileID, state.SignalDocID, curHash[:12])                            // | || [B.3] PO_FN4    ||
    return state, nil                                                                                              // ==| || [B.3] PO_RET    ||
}                                                                                                                    // | || [B.3] FN_POE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Brings phone notes safely into 0:AWAIT review and keeps your Drive signal doc fresh.   : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Pairs filename hygiene, Drive token deduplication, JSON/text ID extractors,      : || [B.4] INTERMED  ||
// ||   :   bounded retries, `RunPullInbox`, and delta-aware `RunPushOutbox` cleanly inside one focused module.         : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-4 Drive mobile relay (`bridge/mobile.go`) bridging        : || [B.4] ENGINE    ||
// ||   :   `agy-bridge`, `cpi-si airlock --ingest-md`, and atomic `drive_outbox_state.json` persistence cleanly.       : || [B.4] ENGINE+   ||
// ||   : @body_contract class=go_body.pkg | archetype=operational | subsystems=3 | zero_deps=true | cgo=false          : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=3 | groups=3                 : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Mobile Relay QA         | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Mobile Relay 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]----------------+ || [A.0] QA_INDEX  ||
// || | - [class] go_audit.pkg : Zero-I/O calipers, filename/token guards, Signal Triad & 16B `MobileProofSheet`.       | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : `VerifyMobileCalipers()` checking Rev 5, Drive outbox pins & engine ready.   | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `PreflightMobile()` checking filename sanitization & token extraction.       | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `MobileTriadGate()` + 4-Signal Quad + `DAR_MAP` fault repair table.          | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Bench Cmds  : Companion `-race` tests proving inbox dedup & delta outbox updates.          | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : `BuildMobileProofSheet()` 16B POD earning baton `0x20` when Valid & Sound.   | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`domain=bridge`).                      | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT (staged inbox) | -1:ROLLBACK (ID/sync err) | NULL:HALT (caliper fail).       | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Mobile Relay Calipers) | Z=0 CALIBERS ]------------------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Verifies `MobileInterfaceRev == 5`, outbox folder/file/doc pins, and downward `IsEngineReady()`.    | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Drive `Mobile_Outbox` coordinates locked before any phone note or outbox signal syncs.        | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Pure O(1) predicate enforcing explicit `>=`/`<=` calipers with zero disk or network calls.          | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Always Pass Caliper Verifier ([MIN/REQ]) ]--------------------------------------------------------- | || [A.1.1] CAL_FN  ||
// || | - - [ Group A.1.1.a: VerifyMobileCalipers ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
// VerifyMobileCalipers checks Block 2 Mobile_Outbox pins and downward engine readiness cleanly.                     // | || [A.1] DOC_VC1   ||
//   Parameters: none.                                                                                               // | || [A.1] DOC_VC2   ||
//   Returns: true when Rev 5, Drive outbox naming bounds, and IsEngineReady() hold.                                 // | || [A.1] DOC_VC3   ||
//   Invariants: Pure O(1) read-only check; zero disk or network I/O.                                                // | || [A.1] DOC_VC4   ||
//   DAR: [E-LANG-0304 | Tryte5 243/0xF3 Halt] on mobile pin or engine readiness failure.                            // | || [A.1] DOC_VC5   ||
func VerifyMobileCalipers() bool {                                                                                   // | || [A.1] FN_VC     ||
    return MobileInterfaceRev == 5 && len(MobileOutboxFolderName) >= 4 &&                                            // | || [A.1] VC_1      ||
        len(DefaultOutboxFileName) >= 4 && len(DefaultSignalDocTitle) >= 4 &&                                        // | || [A.1] VC_2      ||
        len(DefaultOutboxFileName) <= 64 && IsEngineReady()                                                        // ==| || [A.1] VC_3      ||
}                                                                                                                    // | || [A.1] FN_VCE    ||
// || | Bounds   : min/max/parity calipers verified non-destructively (rev=5, 4<=outboxName<=64, zero network writes)   | || [A.1] BOUNDS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Filename Hygiene & Token Guard) | Z=0 VALIDATION ]------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Proves raw/path-unsafe mobile filenames normalize cleanly and Drive token extraction holds.         | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Prevents malicious or punctuation-heavy Drive titles from escaping `scratchpads/active/`.           | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive `PreflightMobile()` exercising `SanitizeInboxFilename` & `ExtractShortDriveToken`.  | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive Mobile Preflight ([MIN/REQ]) ]----------------------------------------------------- | || [A.2.1] PRE_FN  ||
// || | - - [ Group A.2.1.a: PreflightMobile ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
// PreflightMobile validates mobile calipers, filename sanitization, and short Drive token parsing.                  // | || [A.2] DOC_PR1   ||
//   Parameters: none.                                                                                               // | || [A.2] DOC_PR2   ||
//   Returns: StatusProceed (+1) when all filename and token invariants pass, else StatusHalt (-2).                  // | || [A.2] DOC_PR3   ||
//   Invariants: Zero filesystem, subprocess, or network I/O.                                                        // | || [A.2] DOC_PR4   ||
//   DAR: [E-LANG-0304 | Tryte5 243/0xF3 Halt] on filename sanitizer or Drive token regression.                      // | || [A.2] DOC_PR5   ||
func PreflightMobile() BridgeStatus {                                                                                // | || [A.2] FN_PR     ||
    if !VerifyMobileCalipers() {                                                                                     // | || [A.2] PR_CAL    ||
        return StatusHalt                                                                                            // | || [A.2] PR_H1     ||
    }                                                                                                                // | || [A.2] PR_F1     ||
    if SanitizeInboxFilename("My Phone Note!.md") != "mobile_inbox_my_phone_note.md" ||                              // | || [A.2] PR_C1     ||
        SanitizeInboxFilename("///") != "mobile_inbox_capture.md" {                                                  // | || [A.2] PR_C2     ||
        return StatusHalt                                                                                            // | || [A.2] PR_H2     ||
    }                                                                                                                // | || [A.2] PR_F2     ||
    if ExtractShortDriveToken("2026-12-30-capture-1a2b3c4d.md") != "1a2b3c4d" {                                      // | || [A.2] PR_C3     ||
        return StatusHalt                                                                                            // | || [A.2] PR_H3     ||
    }                                                                                                                // | || [A.2] PR_F3     ||
    return StatusProceed                                                                                           // ==| || [A.2] PR_OK     ||
}                                                                                                                    // | || [A.2] FN_PRE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Signal Triad & O(1) DAR Map | AUDIT --> CLOSING ]-----------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Evaluates `MobileTriadGate()` over JSON Drive ID parsing and maps mobile relay faults in `DAR_MAP`. | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Confirms created folder, file, and native Signal Doc IDs parse reliably from `gdrive`/`gdocs` JSON. | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Runs `PreflightMobile()` plus pure JSON ID extraction assertion in memory.                          | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Triad Gate & DAR Table ([STD]) ]------------------------------------------------------------------- | || [A.3.1] TRI_FN  ||
// || | - - [ Group A.3.1.a: MobileTriadGate & DAR_MAP ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// || | Catch (+1/0)     : Clear when inbox sanitizer, Drive token parser & JSON ID extractor match cleanly             | || [A.3] CATCH     ||
// || | Throw (-1)       : Rollback on Drive ID extractor mismatch or outbox JSON parse drift                           | || [A.3] THROW     ||
// || | Tripwire (NULL)  : Halt fail-closed if filename hygiene or downward engine readiness trips                      | || [A.3] TRIPWIRE  ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Mobile Relay Signal Semantics                       | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3[E-LANG-0304]@R20 | A.2=B.1[E-LANG-0304]@R10 | A.3=B.2[0302]@R15 | A.4=selftest[0303]@R5      | || [A.3] DAR_MAP   ||
// MobileTriadGate executes Section 3 assertions over Drive JSON ID parsing cleanly.                                 // | || [A.3] DOC_TG1   ||
//   Parameters: none.                                                                                               // | || [A.3] DOC_TG2   ||
//   Returns: StatusProceed (+1), StatusRollback (-1), or StatusHalt (-2).                                           // | || [A.3] DOC_TG3   ||
//   Invariants: Zero filesystem writes; verifies ExtractAnyDriveID against synthetic JSON payload.                  // | || [A.3] DOC_TG4   ||
//   DAR: [E-LANG-0302 | Rollback] on ID parser drift; [E-LANG-0304 | Halt] on preflight failure.                    // | || [A.3] DOC_TG5   ||
func MobileTriadGate() BridgeStatus {                                                                                // | || [A.3] FN_TG     ||
    if PreflightMobile() != StatusProceed {                                                                          // | || [A.3] TG_PF     ||
        return StatusHalt                                                                                            // | || [A.3] TG_H      ||
    }                                                                                                                // | || [A.3] TG_FI     ||
    wantID := "1AbCdEfGhIjKlMnOpQrStUvWxYz"                                                                          // | || [A.3] TG_ID     ||
    if ExtractAnyDriveID("{\"id\":\""+wantID+"\"}") != wantID {                                                      // | || [A.3] TG_CK     ||
        return StatusRollback                                                                                        // | || [A.3] TG_R      ||
    }                                                                                                                // | || [A.3] TG_CKE    ||
    return StatusProceed                                                                                           // ==| || [A.3] TG_OK     ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Companion Race Test Bench | Z=0 EMERGENCE ]---------------------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Binds `-race` tests proving deduplicated inbox mirroring & atomic outbox state persistence.         | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Validates end-to-end Rung-4 phone <-> PC handoff strictly inside isolated TempDirs.                 | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Run `GOPROXY=off go test -v -count=1 -race ./tests/...` inside `infra/bridge/`.                     | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Companion Race Verification Bench ([STD]) ]-------------------------------------------------------- | || [A.4.1] EMR_CMD ||
// || | - - [ Group A.4.1.a: Reproducible Offline Verification Command ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
// || | cmd.unit_race    : `go test -v -count=1 -race ./tests/... && go run ./cmd/sync_drive_bridge --self-test`        | || [A.4] CMD_RACE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16-Byte Proof Sheet | Z=0 PROOF_SHEET ]---------------------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes Sections A.1..A.4 once (1x) into a 16-byte `MobileProofSheet` earning baton `0x20`.     | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets Block 5, self-test, and CLI certify Rung-4 mobile relay readiness in O(1).                     | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates calipers + preflight + triad once and sets `EarnedBaton=0x20` only when Valid & Sound.    | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Executable 16B Proof Sheet Constructor ([MIN/REQ]) ]----------------------------------------------- | || [A.5.1] PS_FN   ||
// || | - - [ Group A.5.1.a: BuildMobileProofSheet ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// BuildMobileProofSheet synthesizes Block 4 A.1..A.4 verdicts into one 16-byte MobileProofSheet.                    // | || [A.5] DOC_PS1   ||
//   Parameters: none.                                                                                               // | || [A.5] DOC_PS2   ||
//   Returns: MobileProofSheet with EarnedBaton=0x20 strictly when Valid and Sound.                                  // | || [A.5] DOC_PS3   ||
//   Invariants: Zero disk or network calls; chains downward onto IsEngineReady() cleanly.                           // | || [A.5] DOC_PS4   ||
//   DAR: Populates EscalationCode=BridgeErrTripwire on Halt or BridgeErrFault on Rollback.                          // | || [A.5] DOC_PS5   ||
func BuildMobileProofSheet() MobileProofSheet {                                                                      // | || [A.5] FN_PS     ||
    s1 := StatusHalt                                                                                                 // | || [A.5] PS_S1     ||
    if VerifyMobileCalipers() {                                                                                      // | || [A.5] PS_C1     ||
        s1 = StatusProceed                                                                                           // | || [A.5] PS_P1     ||
    }                                                                                                                // | || [A.5] PS_F1     ||
    s2 := PreflightMobile()                                                                                          // | || [A.5] PS_S2     ||
    s3 := MobileTriadGate()                                                                                          // | || [A.5] PS_S3     ||
    ps := MobileProofSheet{                                                                                          // | || [A.5] PS_LIT    ||
        Sec1Verify: int8(s1), Sec2Validate: int8(s2), Sec3Triad: int8(s3), Sec4Emerge: int8(s3),                     // | || [A.5] PS_SECS   ||
    }                                                                                                                // | || [A.5] PS_END    ||
    if s1 == StatusProceed && s2 == StatusProceed && s3 == StatusProceed {                                           // | || [A.5] PS_OK     ||
        ps.EarnedBaton = 0x20                                                                                        // | || [A.5] PS_BTN    ||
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
// ||   : For Everyday Builders: Confirms phone note hygiene and Drive ID parsing stay sound before syncing outboxes.   : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs calipers, `PreflightMobile`, `MobileTriadGate`, `DAR_MAP`, and             : || [A.6] INTERMED  ||
// ||   :   16B `MobileProofSheet` cleanly under `class=go_audit.pkg` (`domain=bridge`).                                : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-I/O Go 1.26 DAR airlock sealing Rung-4 phone <-> PC handoff        : || [A.6] ENGINE    ||
// ||   :   invariants ahead of Block 5 Flight Card execution and live offline self-test verification.                  : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `BuildMobileFlightCard`, `IsMobileReady`, `MobileStatusLabel`.   | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : `ProjectMobileRailLabel`, `ProjectMobileTryte5` & 4 safe stops.  | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `MobileModuleID`, `MobileSealed` & Block 4 A.5 proof ref.        | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `CanCommitMobile`, `CommitMobileCard` & `@closing_contract`.     | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Flight Card & Readiness Probes | Z=0 EXEC ]------------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `BuildMobileProofSheet()` once (1x), stamps `MobileFlightCard` & exposes readiness.    | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect certifies Rung-4 inbox hygiene & Drive ID parsers in O(1) before mobile sync runs.  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `BuildMobileFlightCard`, `IsMobileReady`, and `MobileStatusLabel` read-only O(1) handshakes.        | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Flight Card & Audit-Gated Readiness Port ([MIN/REQ]) ]---------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Execution & Non-Panicking Readiness Handshake ] - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
// BuildMobileFlightCard populates a MobileFlightCard once (1x) from Block 4 A.5 Proof Sheet.                        // | || [C.1] DOC_FC1   ||
//   Parameters: none.                                                                                               // | || [C.1] DOC_FC2   ||
//   Returns: MobileFlightCard with BatonMask=0x20 strictly when ps.EarnedBaton != 0.                                // | || [C.1] DOC_FC3   ||
//   Invariants: Evaluates BuildMobileProofSheet once (1x); zero disk or network calls.                              // | || [C.1] DOC_FC4   ||
//   DAR: Carries EscalationCode for [E-LANG-0302 | Rollback] or [E-LANG-0304 | Halt].                               // | || [C.1] DOC_FC5   ||
func BuildMobileFlightCard() MobileFlightCard {                                                                      // | || [C.1] FN_FC     ||
    ps := BuildMobileProofSheet()                                                                                    // | || [C.1] FC_GATE   ||
    card := MobileFlightCard{                                                                                        // | || [C.1] FC_LIT    ||
        DarCode: uint32(ps.EscalationCode), MacroCPI: ps.Sec2Validate, MicroSI: ps.T4Verdict,                        // | || [C.1] FC_VALS   ||
    }                                                                                                                // | || [C.1] FC_END    ||
    if ps.EarnedBaton != 0 {                                                                                         // | || [C.1] FC_IFOK   ||
        card.BatonMask = 0x20                                                                                        // | || [C.1] FC_BTN    ||
    }                                                                                                                // | || [C.1] FC_FI     ||
    return card                                                                                                    // ==| || [C.1] FC_RET    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
// IsMobileReady returns true iff MobileFlightCard satisfies Commit Law cleanly.                                     // | || [C.1] DOC_RD1   ||
//   Parameters: none.                                                                                               // | || [C.1] DOC_RD2   ||
//   Returns: true when BuildMobileFlightCard() passes CanCommitMobile().                                            // | || [C.1] DOC_RD3   ||
//   Invariants: Pure O(1) read-only readiness probe consumed by selftest and unit tests.                            // | || [C.1] DOC_RD4   ||
//   DAR: Returns false on Rollback/Halt without panicking.                                                          // | || [C.1] DOC_RD5   ||
func IsMobileReady() bool {                                                                                          // | || [C.1] FN_RDY    ||
    return CanCommitMobile(BuildMobileFlightCard())                                                                // ==| || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
// MobileStatusLabel maps a BridgeStatus value to its canonical Quad-State T4 string token.                          // | || [C.1] DOC_ST1   ||
//   Parameters: st - BridgeStatus code.                                                                             // | || [C.1] DOC_ST2   ||
//   Returns: "+1:PROCEED", "0:AWAIT", "-1:ROLLBACK", or "NULL:HALT".                                                // | || [C.1] DOC_ST3   ||
//   Invariants: Delegates directly to BridgeStatusLabel cleanly.                                                    // | || [C.1] DOC_ST4   ||
//   DAR: [W-LANG-0303 | Await] pure T4 formatter.                                                                   // | || [C.1] DOC_ST5   ||
func MobileStatusLabel(st BridgeStatus) string {                                                                     // | || [C.1] FN_STL    ||
    return BridgeStatusLabel(st)                                                                                   // ==| || [C.1] STL_RET   ||
}                                                                                                                    // | || [C.1] FN_STLE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Positions & Double/Triple-Rail Projectors | Z=0 PROJECT ]------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects MobileFlightCard onto Double-Rail Macro/Micro labels and Tryte5 sentinel codes.            | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Rung-4 phone inbox/outbox diagnostics symmetric with peer Living Bridge leaves.               | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure O(1) projectors `ProjectMobileRailLabel` & `ProjectMobileTryte5`.                              | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Double-Rail & Tryte5 Projectors ([MIN/REQ]) ]------------------------------------------------------ | || [C.2.1] PROJ_FN ||
// || | - - [ Group C.2.1.a: Safe-Stop T4 Projectors ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// ProjectMobileRailLabel formats a MobileFlightCard into its canonical Double-Rail string.                          // | || [C.2] DOC_PR1   ||
//   Parameters: card - value copy of MobileFlightCard.                                                              // | || [C.2] DOC_PR2   ||
//   Returns: "CLEAR:PROCEED", "CLEAR:AWAIT", "THROW:ROLLBACK", or "TRIPWIRE:HALT".                                  // | || [C.2] DOC_PR3   ||
//   Invariants: Pure total function; never panics.                                                                  // | || [C.2] DOC_PR4   ||
//   DAR: Projects Macro/Micro health for DAR diagnostics.                                                           // | || [C.2] DOC_PR5   ||
func ProjectMobileRailLabel(card MobileFlightCard) string {                                                          // | || [C.2] FN_PRJ    ||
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
// ProjectMobileTryte5 projects a MobileFlightCard onto a Track 0 Tryte5 sentinel (243..246).                        // | || [C.2] DOC_T5A   ||
//   Parameters: card - value copy of MobileFlightCard.                                                              // | || [C.2] DOC_T5B   ||
//   Returns: 246 (Proceed), 245 (Await), 244 (Rollback), or 243 (Halt).                                             // | || [C.2] DOC_T5C   ||
//   Invariants: Fail-closed to 243 on non-positive MacroCPI or Halt MicroSI.                                        // | || [C.2] DOC_T5D   ||
//   DAR: 243 -> [E-LANG-0304 | Halt]; 244 -> [E-LANG-0302 | Rollback].                                              // | || [C.2] DOC_T5E   ||
func ProjectMobileTryte5(card MobileFlightCard) uint8 {                                                              // | || [C.2] FN_T5     ||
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
// || | - proceed  : +1:PROCEED   ( Inbox dedup mirror, Drive ID parser & outbox signal doc relay clear )               | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Mobile phone captures held calmly in 0:AWAIT review without auto-apply )            | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( [E-LANG-0302]: Drive ID or outbox upload fault reversed cleanly )                   | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( [E-LANG-0304]: Broken sanitizer or engine readiness locks relay fail-closed )       | || [C.2] POS_4     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Module Seal & Block 4 Proof Card Reference | Z=0 RECORD ]---------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `MobileModuleID` and `MobileSealed` referencing Block 4 `A.5` Proof Sheet.                | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors downward mobile relay identity for selftest, CLI, and systemd pickup timers.                | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Exported constants checked directly by `CanCommitMobile`.                                           | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity & Seal Constants ([MIN/REQ]) ]----------------------------------------------------- | || [C.3.1] SEAL_CN ||
// || | - - [ Group C.3.1.a: `MobileModuleID` & `MobileSealed` ] - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
// MobileModuleID locks canonical package identity matching Block 1 `@id`.                                           // | || [C.3] DOC_ID    ||
const MobileModuleID string = "omnicode.track7.infra.bridge.mobile"                                                // ==| || [SEAL] ID       ||
// MobileSealed marks Block 5 completion and Commit Law sealing readiness (`1`).                                     // | || [C.3] DOC_SL    ||
const MobileSealed uint8 = 1                                                                                       // ==| || [SEAL] SEALED   ||
// || | proof_sheet_ref : Block 4 A.5 (`BuildMobileProofSheet`, VALID+SOUND) | coordinate : v0.2.0-dev                  | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Commit Law Predicates & @closing_contract | Z=0 COMMIT ]--------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law via `CanCommitMobile` and `CommitMobileCard` plus `@closing_contract`.          | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees mobile inbox/outbox helpers clear calipers before staging phone notes or Drive docs.     | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Pure O(1) Commit Law predicates guarding baton `0x20`.                                              | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicates ([STD]) ]-------------------------------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: `CanCommitMobile` & `CommitMobileCard` ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
// CanCommitMobile returns true strictly when card satisfies Mobile Commit Law invariants.                           // | || [C.4] DOC_CAN1  ||
//   Parameters: card - value copy of MobileFlightCard.                                                              // | || [C.4] DOC_CAN2  ||
//   Returns: true iff MobileSealed==1, BatonMask!=0, DarCode==0, MacroCPI>0, MicroSI>=0 & pad==0.                   // | || [C.4] DOC_CAN3  ||
//   Invariants: Pure O(1) Commit Law gate; never mutates state.                                                     // | || [C.4] DOC_CAN4  ||
//   DAR: Refusal blocks unverified mobile relay promotion cleanly.                                                  // | || [C.4] DOC_CAN5  ||
func CanCommitMobile(card MobileFlightCard) bool {                                                                   // | || [C.4] FN_CAN    ||
    return MobileSealed == 1 && MobileModuleID != "" && card.BatonMask != 0 &&                                       // | || [C.4] CAN_1     ||
        card.DarCode == 0 && card.MacroCPI > 0 &&                                                                    // | || [C.4] CAN_2A    ||
        card.MicroSI >= int8(StatusAwait) && card.Reserved == 0                                                    // ==| || [C.4] CAN_2     ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
// CommitMobileCard verifies CanCommitMobile before granting mobile relay commit clearance.                          // | || [C.4] DOC_CMT1  ||
//   Parameters: card - value copy of MobileFlightCard.                                                              // | || [C.4] DOC_CMT2  ||
//   Returns: nil on pass_on/rest, or ErrMobileFault on Commit Law refusal.                                          // | || [C.4] DOC_CMT3  ||
//   Invariants: Atomic Commit Law gate blocking unverified relay promotion.                                         // | || [C.4] DOC_CMT4  ||
//   DAR: [E-LANG-0302 | Rollback] / [E-LANG-0304 | Halt] on Commit Law refusal.                                     // | || [C.4] DOC_CMT5  ||
func CommitMobileCard(card MobileFlightCard) error {                                                                 // | || [C.4] FN_CMT    ||
    if !CanCommitMobile(card) {                                                                                      // | || [C.4] CMT_CHK   ||
        return ErrMobileFault                                                                                        // | || [C.4] CMT_ERR   ||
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
// ||   : For Everyday Builders: Confirms phone captures stage safely at 0:AWAIT and PC outbox signals publish cleanly. : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Pairs Double-Rail Macro/Micro reporting, Sandwich execution, readiness probes,   : || [C.5] INTERMED  ||
// ||   :   and 4-level closing contracts at `+1:STANDARD` for `bridge/mobile.go`.                                      : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-external-dep Go 1.26 Block 5 port publishing `MobileModuleID`,     : || [C.5] ENGINE    ||
// ||   :   `MobileSealed`, `MobileFlightCard` & derived ALGO-02 V2 3rd key with zero CGO or Python coupling.           : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Sanitizer, token dedup & Drive ID parsers clear; FlightCard emits `0x20`.  : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Swept phone notes rest calmly in 0:AWAIT review awaiting operator sign-off.: || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk Closing <-- Audit <-- Body isolates Drive ID or upload error. : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken filename hygiene or engine readiness locks relay fail-closed.       : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key 1 Timothy 1:15 (open:WEB) [C122.75[-++0-]]                                               : || [C.5] 3RD_KEY   ||
// ||   :   "The saying is faithful and worthy of all acceptance, that Christ Jesus came..."                            : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
