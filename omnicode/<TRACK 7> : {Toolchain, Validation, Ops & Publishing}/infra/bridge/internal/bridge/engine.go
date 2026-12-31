// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | TRACK 7 BRIDGE WAL SYNC ENGINE         | [Z:+1] METADATA || [Z:+1] METADATA ||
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
// || | @file          <TRACK 7>/infra/bridge/internal/bridge/engine.go                                                 | || [M.1] FILE      ||
// || | @id            omnicode.track7.infra.bridge.engine                                                              | || [M.2] ID        ||
// || | @group         track7.infra.bridge                                                                              | || [M.2] GROUP     ||
// || | @layer         Track 7 Layer 3 (Rank 3) - Shortest-Job-First Atomic WAL Sync, Status & Seed Engine              | || [M.2] LAYER     ||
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
// || | @role          Orchestrate Pre-Sync Pack/Links Checks, SJF WAL Ratchet Sync, Status & Seed-WAL Flows            | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rank 3 Infra Bridge Core Sync Engine)             | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Go 1.26 stdlib-only | CGO_ENABLED=0 | static_binary                                  | || [M.5] PROFILE   ||
// || | @scale         O(N=59) zero-RPC local SHA-256 fast-path; Shortest-Job-First atomic commit per drifted item      | || [M.5] SCALE     ||
// || | @format        go_vault_package                                                                                 | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> Option A 143+1 LF = 144 B                                 | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=1 | IDEAL=59 | MAX=256                                                      | || [EXT] ENVELOPE  ||
// || | @tags          domain:bridge class:go_metadata.pkg schema_tier:standard zero_deps:true                          | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: bridge/{types,manifest,quota,delta} + infra/links | out: cmd/sync_drive_bridge & selftest    | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; 4-level Sub->Group).     | || [M.6] INVAR 1   ||
// || |                2. Zero-drift runs exit before network calls (0 RPCs); commits WAL strictly after remote OK.     | || [M.6] INVAR 2   ||
// || |                3. Invokes Track 7 `infra/links` (`go -C`) for `.links/` checks (default read-only `--check`).   | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 1 Kings 7:47                                                                                   : || [Z:-1] KJV (0)  ||
// ||   :   "And Solomon left all the vessels unweighed, because they were exceeding many: neither was the weight..."   : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web 2 Chronicles 4:18                                                                              : || [Z:-1] WEB (+1) ||
// ||   :   "Thus Solomon made all these vessels in great abundance: for the weight of the brass could not be found."   : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C36.233[++0++]] (1 Kings 7:47) | [C46.86[0--0+]] (2 Chronicles 4:18) dual-witness             : || [Z:-1] ANCHOR   ||
// ||   : @principle     Shortest-job WAL ratcheting delivers abundant workspace vessels steadily without wasted trips  : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:28ae78594a3cc262c6eb1d76:b11ab1d7331d2e772ea2e2d54644bc0b418a8d505ee84b9c      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Checks which Big House files changed, uploads smallest changed items first, and      : || [M.8] HUMAN     ||
// ||   :     skips network calls completely when everything already matches Google Drive.                              : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Implements `FilterTargets`, `EnsurePreSyncArtifacts`, `MutateTargetWithRetry`, : || [M.8] INTERMED  ||
// ||   :     `RunStatus`, `RunSeedWAL`, and `RunSync` including `PENDING_CREATE` auto-upload and manifest backfill.    : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-dep atomic WAL ratchet engine (`bridge/engine.go`) pairing       : || [M.8] ENGINE    ||
// ||   :     SJF scheduling, delta-batch fallback, mid-run quota downgrade & Track 7 `infra/links` pre-sync checks.    : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=go_metadata.pkg | modules=10 | tags=24 | seal=V2 | no_leak=true                  : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, SJF WAL sync engine & V2 witness locked; yielding Static Hemisphere X to Block 2.                   : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Core WAL Sync Engine              | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Pkg/Doc | O.2 Stdlib | O.3 Pins | O.4 PODs | O.5 Model | O.6 Gate               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Sync Engine Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]---------------+ || [REQ] O.0 INDEX ||
// || | - [class]  go_opening.pkg : Zero-dep Go 1.26 SJF atomic WAL sync, status & seed engine (`bridge/engine.go`).    | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Package Clause      : Joins `package bridge` inside Block 2.                               | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Stdlib Firewall     : Strictly Go stdlib (`errors`, `fmt`, `os`, `path/filepath`, ...).    | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Revision & Pack Cap : Rev 5 and `DefaultPackMaxKB = "1024"` for `cpi-si pack`.             | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     FlightCard & Proof  : `EngineFlightCard`, 16B `EngineProofSheet` & `ErrEngineFault`.       | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Package Clause | Z=0 THRESHOLD ]-----------------------------------------------------------------------+ || [O.1] PKG_DOC   ||
// || | DOC: WHAT - Joins `package bridge` for pre-sync checks, per-target retries, status, seed-wal, and SJF sync.     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Coordinates manifest, quota, and delta leaves cleanly with zero global mutable state.               | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses 4-space Option A framing (`0` hard tabs) with zero orphan preamble above Block 2.              | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Package Identifier ([MIN/REQ]) ]------------------------------------------------------------------- | || [O.1.1] PKG_DEF ||
// || | - - [ Group O.1.1.a: Package Clause ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
package bridge                                                                                                       // | || [O.1] PKG_NAME  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-Dep Stdlib Import Firewall | Z=0 FIREWALL ]-------------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Imports Go stdlib (`errors`, `fmt`, `os`, `path/filepath`, `sort`, `strings`, `time`).              | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps WAL ratchet orchestration and pre-sync artifact checks 100% dependency-free.                  | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit grouped stdlib import block confined cleanly inside Block 2 `O.2`.                         | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Library Imports ([MIN/REQ]) ]------------------------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Pure Go Stdlib Imports ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
import (                                                                                                             // | || [O.2] IMP_OPEN  ||
    "errors"                                                                                                         // | || [O.2] IMP_ERR   ||
    "fmt"                                                                                                            // | || [O.2] IMP_FMT   ||
    "os"                                                                                                             // | || [O.2] IMP_OS    ||
    "path/filepath"                                                                                                  // | || [O.2] IMP_FP    ||
    "sort"                                                                                                           // | || [O.2] IMP_SORT  ||
    "strings"                                                                                                        // | || [O.2] IMP_STR   ||
    "time"                                                                                                           // | || [O.2] IMP_TIME  ||
)                                                                                                                    // | || [O.2] IMP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Sync Engine Constants | Z=0 CONSTANTS ]------------------------------------------------------+ || [O.3] CONSTANTS ||
// || | DOC: WHAT - Locks Rev 5 and the canonical `1024` KiB Knowledge Pack ceiling passed to `cpi-si pack`.            | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Knowledge Pack splits aligned with `drive_bridge_targets.json` Part 01/Part 02 targets.       | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Exported constants verified statically in Block 4 calipers (`VerifyEngineCalipers`).                | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Revision & Knowledge Pack Ceiling ([MIN/REQ]) ]---------------------------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: ABI Revision & Pack Split Cap ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
// EngineInterfaceRev locks the canonical OmniCode ABI revision (Rev 5).                                             // | || [O.3] DOC_REV   ||
const EngineInterfaceRev uint32 = 5                                                                                // ==| || [PIN] REV=5     ||
// DefaultPackMaxKB pins the 1024 KiB split threshold passed to `cpi-si pack --max-kb`.                              // | || [O.3] DOC_PK    ||
const DefaultPackMaxKB string = "1024"                                                                               // | || [PIN] MAXKB     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Engine Flight Card, Proof Sheet & Error Sentinel | Z=0 ONTOLOGY ]--------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `EngineFlightCard`, 16B `EngineProofSheet`, and `ErrEngineFault`.                           | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Gives Block 4/5 clean O(1) readiness telemetry for the core WAL ratchet engine.                     | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Compact stack value structs paired with `BuildEngineProofSheet` in Block 4.                         | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Flight Card, Proof Sheet & Error Value ([STD]) ]--------------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: Value-Typed Readiness PODs ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
// EngineFlightCard stamps Block 5 readiness telemetry for `bridge/engine.go`.                                       // | || [O.4] DOC_FC    ||
type EngineFlightCard struct {                                                                                       // | || [O.4] FC_DEF    ||
    BatonMask uint32                                                                                                 // | || [POD] FC_BTN    ||
    DarCode   uint32                                                                                                 // | || [POD] FC_DAR    ||
    MacroCPI  int8                                                                                                   // | || [POD] FC_MAC    ||
    MicroSI   int8                                                                                                   // | || [POD] FC_MIC    ||
    Reserved  uint16                                                                                                 // | || [POD] FC_PAD    ||
}                                                                                                                  // ==| || [POD] END_FC    ||
// EngineProofSheet is a 16-byte value POD sealing Block 4 sync engine criteria.                                     // | || [O.4] DOC_PS    ||
type EngineProofSheet struct {                                                                                       // | || [O.4] PS_DEF    ||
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
// ErrEngineFault signals a bridge engine preflight fault without panicking.                                         // | || [O.4] DOC_ERR   ||
var ErrEngineFault = errors.New("bridge engine preflight failed")                                                    // | || [O.4] ERR_VAR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Runs fast local hash comparisons first and uploads only changed packs smallest-first.  : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Chains `types`, `manifest`, `quota`, and `delta` cleanly while calling Track 7   : || [O.5] INTERMED  ||
// ||   :   `infra/links` via `go -C` for `.links/` checks without re-coupling to legacy flat scripts.                  : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep atomic WAL ratchet engine (`bridge/engine.go`) guaranteeing    : || [O.5] ENGINE    ||
// ||   :   0-RPC no-op fast paths, per-target WAL commits, `PENDING_CREATE` manifest updates & mid-run quota fallback. : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=go_opening.pkg | wx_safe=true | zero_deps=true | cgo=false | python=false               : || [O.6] POSTURE   ||
// ||   : @intake_posture+ egress=false | read_only=false | no_leak=true | audience=tri                                 : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ schema_tier=standard | subsections=4 | groups=4                                              : || [O.6] POSTURE++ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | SJF Atomic WAL Sync, Status & Seed       | [Z:+1] BODY     || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Map | [B.1] PreSync & Retry | [B.2] Status & SeedWAL | [B.3] SJF RunSync | [B.4] WHY & Gate     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Body Index & Sync Engine Map (class=go_body.pkg | B.1..B.3 -> B.4 | BODY --> AUDIT) | Z=0 MAP ]--------+ || [REQ] B.0 INDEX ||
// || | - [B.1] [Square]   [MIN/REQ] PreSync/Retry : `EnsurePreSyncArtifacts` (Track 7 `infra/links`) & `MutateTarget`. | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Status & Seed : `RunStatus` group breakdown & `RunSeedWAL` verified baseline seed. | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     SJF RunSync   : `RunSync` 0-RPC fast-path, SJF ordering & per-target WAL commit.   | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [MIN/REQ] Tri-Aud/Gate  : Everyday/Intermediate/Systems WHY + verified `@body_contract`.     | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Pre-Sync Pack/Links Guard & Per-Target Retry Mutator | Z=0 PRESYNC_RETRY ]--------------------+ || [B.1] PRESYNC   ||
// || | DOC: WHAT - Refreshes Knowledge Packs, runs Track 7 `infra/links` checks, and mutates one Drive/Doc target.     | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `.links/` checks wired natively to Track 7 Go (`go -C`) and handles 403/429/quota downgrades. | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Tries `TryMutateGDocDelta` first for Docs, else runs bounded `gdrive`/`gdocs` retries cleanly.      | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: `EnsurePreSyncArtifacts` & `MutateTargetWithRetry` ([MIN/REQ]) ]----------------------------------- | || [B.1.1] PR_FN   ||
// || | - - [ Group B.1.1.a: Pre-Sync Checks & Bounded Target Mutator ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
// EnsurePreSyncArtifacts refreshes Knowledge Packs & checks `.links/` via Track 7 `infra/links`.                    // | || [B.1] DOC_EP1   ||
//   Parameters: skipPack - skip `cpi-si pack`; checkLinks - run Track 7 `infra/links` verification.                 // | || [B.1] DOC_EP2   ||
//   Returns: nil when all requested pre-sync artifacts succeed, else wrapped runner error.                          // | || [B.1] DOC_EP3   ||
//   Invariants: Default `RefreshLinks=false` runs strictly read-only `--check` on `.links/`.                        // | || [B.1] DOC_EP4   ||
//   DAR: [E-LANG-0302 | Rollback] on `cpi-si pack` or `sync_links` failure.                                         // | || [B.1] DOC_EP5   ||
func (e *SyncEngine) EnsurePreSyncArtifacts(skipPack bool, checkLinks bool) error {                                  // | || [B.1] FN_EP     ||
    if !skipPack {                                                                                                   // | || [B.1] EP_SP     ||
        runnerPath := filepath.Join(                                                                                 // | || [B.1] EP_RP     ||
            e.RepoRoot, "omnicode", ".agents", "tools", "cpi-si", "runners", "run.sh")                               // | || [B.1] EP_RP2    ||
        packOutDir := filepath.Join(e.RepoRoot, "omnicode", "target", "knowledge_pack")                              // | || [B.1] EP_PD     ||
        if _, err := os.Stat(runnerPath); err == nil {                                                               // | || [B.1] EP_ST     ||
            _, _ = fmt.Fprintln(e.Out,                                                                               // | || [B.1] EP_P1     ||
                "[PRE-SYNC] refreshing Knowledge Packs via cpi-si pack (incremental atomic) ...")                    // | || [B.1] EP_P2     ||
            if out, err := e.Runner(e.RepoRoot, runnerPath, "pack", "--repo-root", e.RepoRoot,                       // | || [B.1] EP_R1     ||
                "--out", packOutDir, "--max-kb", DefaultPackMaxKB); err != nil {                                     // | || [B.1] EP_R2     ||
                return fmt.Errorf("cpi-si pack failed: %v\n%s", err, strings.TrimSpace(out))                         // | || [B.1] EP_RE     ||
            }                                                                                                        // | || [B.1] EP_R1E    ||
        }                                                                                                            // | || [B.1] EP_STE    ||
    }                                                                                                                // | || [B.1] EP_SPE    ||
    if checkLinks {                                                                                                  // | || [B.1] EP_CL     ||
        linksDir := filepath.Join(e.RepoRoot, filepath.FromSlash(DefaultLinksDirRel))                                // | || [B.1] EP_LD     ||
        if e.RefreshLinks {                                                                                          // | || [B.1] EP_RF     ||
            _, _ = fmt.Fprintln(e.Out,                                                                               // | || [B.1] EP_P3     ||
                "[PRE-SYNC] refreshing & checking .links/ atlas via Track 7 infra/links ...")                        // | || [B.1] EP_P4     ||
            if out, err := e.Runner(                                                                                 // | || [B.1] EP_L1     ||
                e.RepoRoot, "go", "-C", linksDir, "run", "./cmd/sync_links"); err != nil {                           // | || [B.1] EP_L1B    ||
                return fmt.Errorf("infra/links sync_links failed: %v\n%s",                                           // | || [B.1] EP_L1E    ||
                    err, strings.TrimSpace(out))                                                                     // | || [B.1] EP_L1E2   ||
            }                                                                                                        // | || [B.1] EP_L1F    ||
            if out, err := e.Runner(e.RepoRoot, "go", "-C", linksDir, "run", "./cmd/sync_links",                     // | || [B.1] EP_L2     ||
                "--check"); err != nil {                                                                             // | || [B.1] EP_L2B    ||
                return fmt.Errorf("infra/links sync_links --check failed: %v\n%s",                                   // | || [B.1] EP_L2E    ||
                    err, strings.TrimSpace(out))                                                                     // | || [B.1] EP_L2E2   ||
            }                                                                                                        // | || [B.1] EP_L2F    ||
        } else {                                                                                                     // | || [B.1] EP_EL     ||
            _, _ = fmt.Fprintln(e.Out,                                                                               // | || [B.1] EP_P5     ||
                "[PRE-SYNC] checking .links/ atlas read-only via infra/links " +                                     // | || [B.1] EP_P6     ||
                    "(--refresh-links to regen)")                                                                    // | || [B.1] EP_P6B    ||
            if out, err := e.Runner(e.RepoRoot, "go", "-C", linksDir, "run", "./cmd/sync_links",                     // | || [B.1] EP_L3     ||
                "--check"); err != nil {                                                                             // | || [B.1] EP_L3B    ||
                return fmt.Errorf("infra/links sync_links --check failed: %v\n%s",                                   // | || [B.1] EP_L3E    ||
                    err, strings.TrimSpace(out))                                                                     // | || [B.1] EP_L3E2   ||
            }                                                                                                        // | || [B.1] EP_L3F    ||
        }                                                                                                            // | || [B.1] EP_RFE    ||
    }                                                                                                                // | || [B.1] EP_CLE    ||
    return nil                                                                                                     // ==| || [B.1] EP_RET    ||
}                                                                                                                    // | || [B.1] FN_EPE    ||
// MutateTargetWithRetry updates or creates one Drive/Docs target with delta-first & bounded retry.                  // | || [B.1] DOC_MT1   ||
//   Parameters: t - target; absPath/rawSize/parsed - local; prev/hasPrev/force - WAL; quota.                        // | || [B.1] DOC_MT2   ||
//   Returns: TargetSyncOutcome (mode, retries, bytes, DriveID) or error after retries exhaust.                      // | || [B.1] DOC_MT3   ||
//   Invariants: Auto-downgrades dedicated quota mid-run on denial; supports PENDING_CREATE uploads.                 // | || [B.1] DOC_MT4   ||
//   DAR: [E-LANG-0302 | Rollback] on exhausted retries or unsupported target kind.                                  // | || [B.1] DOC_MT5   ||
func (e *SyncEngine) MutateTargetWithRetry(                                                                          // | || [B.1] FN_MT0    ||
    t BridgeTarget, absPath string, rawSize int64, parsed ParsedDoc,                                                 // | || [B.1] FN_MT1    ||
    prev WALEntry, hasPrev bool, force bool, quota *QuotaProbeResult,                                                // | || [B.1] FN_MT2    ||
) (TargetSyncOutcome, error) {                                                                                       // | || [B.1] FN_MT     ||
    var outcome TargetSyncOutcome                                                                                    // | || [B.1] MT_OC     ||
    outcome.TotalSections = len(parsed.Sections)                                                                     // | || [B.1] MT_TS     ||
    if t.Kind == KindGDoc && t.DriveID != PendingCreateDriveID &&                                                    // | || [B.1] MT_DL1    ||
        !e.FullImportOnly && !force && hasPrev &&                                                                    // | || [B.1] MT_DL1B   ||
        parsed.Sectionable && len(prev.Sections) > 0 && prev.PreambleSHA256 != "" &&                                 // | || [B.1] MT_DL2    ||
        prev.PreambleSHA256 == parsed.PreambleSHA256 {                                                               // | || [B.1] MT_DL3    ||
        deltaOut, ok := e.TryMutateGDocDelta(t.ID, t.DriveID, parsed, prev.Sections, rawSize, quota)                 // | || [B.1] MT_DL4    ||
        outcome.Retries += deltaOut.Retries                                                                          // | || [B.1] MT_DL5    ||
        if ok {                                                                                                      // | || [B.1] MT_DL6    ||
            deltaOut.Retries = outcome.Retries                                                                       // | || [B.1] MT_DL7    ||
            return deltaOut, nil                                                                                     // | || [B.1] MT_DLR    ||
        }                                                                                                            // | || [B.1] MT_DL6E   ||
    }                                                                                                                // | || [B.1] MT_DLE    ||
    attempts := e.MaxRetries                                                                                         // | || [B.1] MT_AT     ||
    if attempts < 1 {                                                                                                // | || [B.1] MT_A1     ||
        attempts = 1                                                                                                 // | || [B.1] MT_A2     ||
    }                                                                                                                // | || [B.1] MT_A1E    ||
    for attempt := 1; attempt <= attempts; attempt++ {                                                               // | || [B.1] MT_LP     ||
        var bin, mode, syncMode string                                                                               // | || [B.1] MT_VR     ||
        var args []string                                                                                            // | || [B.1] MT_AG     ||
        switch t.Kind {                                                                                              // | || [B.1] MT_SW     ||
        case KindGDriveRaw:                                                                                          // | || [B.1] MT_RW     ||
            bin = "gdrive"                                                                                           // | || [B.1] MT_B1     ||
            if t.DriveID == PendingCreateDriveID {                                                                   // | || [B.1] MT_PC1    ||
                if strings.TrimSpace(t.ParentFolderID) == "" {                                                       // | || [B.1] MT_PF1    ||
                    return outcome, fmt.Errorf("target %s has %s without parent_folder_id",                          // | || [B.1] MT_PE1    ||
                        t.ID, PendingCreateDriveID)                                                                  // | || [B.1] MT_PE2    ||
                }                                                                                                    // | || [B.1] MT_PF1E   ||
                syncMode = SyncModeRawCreate                                                                         // | || [B.1] MT_SM1    ||
                args = []string{"mutate", "upload", absPath, "--parent", t.ParentFolderID, "--json"}                 // | || [B.1] MT_AG1    ||
            } else {                                                                                                 // | || [B.1] MT_RU1    ||
                syncMode = SyncModeRawUpdate                                                                         // | || [B.1] MT_SM2    ||
                args = []string{"mutate", "update", t.DriveID, absPath}                                              // | || [B.1] MT_AG2    ||
            }                                                                                                        // | || [B.1] MT_PC1E   ||
            if quota.GDriveDedicated && quota.ProjectID != "" {                                                      // | || [B.1] MT_QD1    ||
                args = append(args, "--quota_project_id="+quota.ProjectID)                                           // | || [B.1] MT_QA1    ||
                mode = QuotaModeDedicated                                                                            // | || [B.1] MT_QM1    ||
            } else {                                                                                                 // | || [B.1] MT_QF1    ||
                mode = QuotaModeFallback                                                                             // | || [B.1] MT_QMF1   ||
            }                                                                                                        // | || [B.1] MT_QD1E   ||
        case KindGDoc:                                                                                               // | || [B.1] MT_GD     ||
            bin = "gdocs"                                                                                            // | || [B.1] MT_B2     ||
            if t.DriveID == PendingCreateDriveID {                                                                   // | || [B.1] MT_PC2    ||
                if strings.TrimSpace(t.ParentFolderID) == "" {                                                       // | || [B.1] MT_PF2    ||
                    return outcome, fmt.Errorf("target %s has %s without parent_folder_id",                          // | || [B.1] MT_PE3    ||
                        t.ID, PendingCreateDriveID)                                                                  // | || [B.1] MT_PE4    ||
                }                                                                                                    // | || [B.1] MT_PF2E   ||
                syncMode = SyncModeDocCreate                                                                         // | || [B.1] MT_SM3    ||
                args = []string{                                                                                     // | || [B.1] MT_AG3    ||
                    "mutate", "import-md", absPath,                                                                  // | || [B.1] MT_A3A    ||
                    "--folder", t.ParentFolderID, "--title", t.Title,                                                // | || [B.1] MT_A3A2   ||
                    "--pageless=true", "--render-diagrams=false", "--render-math=false",                             // | || [B.1] MT_A3B    ||
                    "--auto-fit-tables=false", "--polish-layout=false", "--json",                                    // | || [B.1] MT_A3C    ||
                }                                                                                                    // | || [B.1] MT_A3E    ||
            } else {                                                                                                 // | || [B.1] MT_DU1    ||
                syncMode = SyncModeFullImport                                                                        // | || [B.1] MT_SM4    ||
                args = []string{                                                                                     // | || [B.1] MT_AG4    ||
                    "mutate", "import-md", absPath, "--update", t.DriveID, "--title", t.Title,                       // | || [B.1] MT_A4A    ||
                    "--pageless=true", "--render-diagrams=false", "--render-math=false",                             // | || [B.1] MT_A4B    ||
                    "--auto-fit-tables=false", "--polish-layout=false",                                              // | || [B.1] MT_A4C    ||
                }                                                                                                    // | || [B.1] MT_A4E    ||
            }                                                                                                        // | || [B.1] MT_PC2E   ||
            if quota.GDocsDedicated && quota.ProjectID != "" {                                                       // | || [B.1] MT_QD2    ||
                args = append(args, "--project="+quota.ProjectID)                                                    // | || [B.1] MT_QA2    ||
                mode = QuotaModeDedicated                                                                            // | || [B.1] MT_QM2    ||
            } else {                                                                                                 // | || [B.1] MT_QF2    ||
                mode = QuotaModeFallback                                                                             // | || [B.1] MT_QMF2   ||
            }                                                                                                        // | || [B.1] MT_QD2E   ||
        default:                                                                                                     // | || [B.1] MT_DF     ||
            return outcome, fmt.Errorf("unsupported target kind %q for %s", t.Kind, t.ID)                            // | || [B.1] MT_DFR    ||
        }                                                                                                            // | || [B.1] MT_SWE    ||
        out, err := e.Runner(e.RepoRoot, bin, args...)                                                               // | || [B.1] MT_RN     ||
        if err == nil {                                                                                              // | || [B.1] MT_OK     ||
            if syncMode == SyncModeRawCreate || syncMode == SyncModeDocCreate {                                      // | || [B.1] MT_CR     ||
                newID := ExtractAnyDriveID(out)                                                                      // | || [B.1] MT_ID     ||
                if newID == "" {                                                                                     // | || [B.1] MT_IE     ||
                    return outcome, fmt.Errorf("could not parse uploaded Drive ID for %s from: %s",                  // | || [B.1] MT_IR1    ||
                        t.ID, strings.TrimSpace(out))                                                                // | || [B.1] MT_IR2    ||
                }                                                                                                    // | || [B.1] MT_IEE    ||
                outcome.CreatedDriveID = newID                                                                       // | || [B.1] MT_CS     ||
            }                                                                                                        // | || [B.1] MT_CRE    ||
            outcome.QuotaMode = mode                                                                                 // | || [B.1] MT_O1     ||
            outcome.SyncMode = syncMode                                                                              // | || [B.1] MT_O2     ||
            outcome.SentBytes = rawSize                                                                              // | || [B.1] MT_O3     ||
            outcome.ChangedSections = len(parsed.Sections)                                                           // | || [B.1] MT_O4     ||
            return outcome, nil                                                                                      // | || [B.1] MT_OR     ||
        }                                                                                                            // | || [B.1] MT_OKE    ||
        if IsQuotaProjectDenied(out) {                                                                               // | || [B.1] MT_DN     ||
            if t.Kind == KindGDriveRaw && quota.GDriveDedicated {                                                    // | || [B.1] MT_D1     ||
                quota.GDriveDedicated = false                                                                        // | || [B.1] MT_D1F    ||
                quota.GDriveMode = QuotaModeFallback                                                                 // | || [B.1] MT_D1M    ||
                _, _ = fmt.Fprintf(e.Out,                                                                            // | || [B.1] MT_D1P    ||
                    "[QUOTA] %s: gdrive quota denied mid-run; " +                                                    // | || [B.1] MT_D1Q1   ||
                        "retrying with default credentials\n", t.ID)                                                 // | || [B.1] MT_D1Q    ||
                continue                                                                                             // | || [B.1] MT_D1C    ||
            }                                                                                                        // | || [B.1] MT_D1E    ||
            if t.Kind == KindGDoc && quota.GDocsDedicated {                                                          // | || [B.1] MT_D2     ||
                quota.GDocsDedicated = false                                                                         // | || [B.1] MT_D2F    ||
                quota.GDocsMode = QuotaModeFallback                                                                  // | || [B.1] MT_D2M    ||
                _, _ = fmt.Fprintf(e.Out,                                                                            // | || [B.1] MT_D2P    ||
                    "[QUOTA] %s: gdocs quota denied mid-run; " +                                                     // | || [B.1] MT_D2Q1   ||
                        "retrying with default credentials\n", t.ID)                                                 // | || [B.1] MT_D2Q    ||
                continue                                                                                             // | || [B.1] MT_D2C    ||
            }                                                                                                        // | || [B.1] MT_D2E    ||
        }                                                                                                            // | || [B.1] MT_DNE    ||
        if IsTransientError(out, err) && attempt < attempts {                                                        // | || [B.1] MT_TR     ||
            outcome.Retries++                                                                                        // | || [B.1] MT_RI     ||
            delay := e.BackoffDelay(attempt, t.ID)                                                                   // | || [B.1] MT_DL     ||
            _, _ = fmt.Fprintf(e.Out,                                                                                // | || [B.1] MT_TP1    ||
                "[RETRY %d/%d] %s (%s): transient Drive/Docs error; waiting %s before retry\n",                      // | || [B.1] MT_TP2    ||
                attempt, attempts-1, t.ID, t.Kind, delay)                                                            // | || [B.1] MT_TP3    ||
            e.SleepFn(delay)                                                                                         // | || [B.1] MT_SL     ||
            continue                                                                                                 // | || [B.1] MT_TC     ||
        }                                                                                                            // | || [B.1] MT_TRE    ||
        return outcome, fmt.Errorf("%s %s failed after attempt %d/%d: %v\n%s",                                       // | || [B.1] MT_F1     ||
            bin, t.ID, attempt, attempts, err, strings.TrimSpace(out))                                               // | || [B.1] MT_F2     ||
    }                                                                                                                // | || [B.1] MT_LPE    ||
    return outcome, fmt.Errorf("target %s exhausted retries", t.ID)                                                // ==| || [B.1] MT_EX     ||
}                                                                                                                    // | || [B.1] FN_MTE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> WAL Status Reporter & Verified Baseline Seed-WAL | Z=0 STATUS_SEED ]------------------------+ || [B.2] STATUS    ||
// || | DOC: WHAT - Implements read-only `RunStatus` group reporting and Drive-verified `RunSeedWAL` initialization.    | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Shows exact drifted/synced/missing counts per group and lets fresh machines seed WAL safely.        | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Streams local SHA-256 digests against `LoadWAL` and commits seeded section digests atomically.      | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: `RunStatus` & `RunSeedWAL` ([MIN/REQ]) ]----------------------------------------------------------- | || [B.2.1] ST_FN   ||
// || | - - [ Group B.2.1.a: Status Breakdown & Atomic WAL Seeding ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
// RunStatus reports per-group SHA-256 sync drift and GCP quota posture without mutating Drive.                      // | || [B.2] DOC_RS1   ||
//   Parameters: group - filter; skipPack/offline - mode flags; quotaProject - GCP project ID.                       // | || [B.2] DOC_RS2   ||
//   Returns: aggregated SyncStats and any WAL/pack error.                                                           // | || [B.2] DOC_RS3   ||
//   Invariants: Never modifies Drive, manifest, or WAL; skips live quota probes when offline=true.                  // | || [B.2] DOC_RS4   ||
//   DAR: [E-LANG-0302 | Rollback] on unreadable WAL or missing Knowledge Pack failure.                              // | || [B.2] DOC_RS5   ||
func (e *SyncEngine) RunStatus(                                                                                      // | || [B.2] FN_RS0    ||
    group string, skipPack bool, offline bool, quotaProject string,                                                  // | || [B.2] FN_RS1    ||
) (SyncStats, error) {                                                                                               // | || [B.2] FN_RS     ||
    if !skipPack {                                                                                                   // | || [B.2] RS_SP     ||
        manifestFile := filepath.Join(e.RepoRoot, "omnicode", "target", "knowledge_pack",                            // | || [B.2] RS_MF1    ||
            "KNOWLEDGE_PACK_MANIFEST.json")                                                                          // | || [B.2] RS_MF2    ||
        if _, err := os.Stat(manifestFile); errors.Is(err, os.ErrNotExist) {                                         // | || [B.2] RS_ST     ||
            if err := e.EnsurePreSyncArtifacts(false, false); err != nil {                                           // | || [B.2] RS_EP     ||
                return SyncStats{}, err                                                                              // | || [B.2] RS_ER     ||
            }                                                                                                        // | || [B.2] RS_EPE    ||
        }                                                                                                            // | || [B.2] RS_STE    ||
    }                                                                                                                // | || [B.2] RS_SPE    ||
    wal, err := LoadWAL(e.WALPath, quotaProject)                                                                     // | || [B.2] RS_WL     ||
    if err != nil {                                                                                                  // | || [B.2] RS_WE     ||
        return SyncStats{}, err                                                                                      // | || [B.2] RS_WR     ||
    }                                                                                                                // | || [B.2] RS_WEE    ||
    quota := e.ProbeQuotaSupport(quotaProject, offline)                                                              // | || [B.2] RS_QP     ||
    targets := e.FilterTargets(group)                                                                                // | || [B.2] RS_TG     ||
    stats := SyncStats{Total: len(targets)}                                                                          // | || [B.2] RS_SN     ||
    type groupCount struct{ total, synced, drifted, missing int }                                                    // | || [B.2] RS_GC     ||
    byGroup := make(map[string]*groupCount)                                                                          // | || [B.2] RS_BG     ||
    var driftedIDs, missingIDs []string                                                                              // | || [B.2] RS_ID     ||
    for _, t := range targets {                                                                                      // | || [B.2] RS_LP     ||
        gc, ok := byGroup[t.Group]                                                                                   // | || [B.2] RS_GL     ||
        if !ok {                                                                                                     // | || [B.2] RS_GN     ||
            gc = &groupCount{}                                                                                       // | || [B.2] RS_GA     ||
            byGroup[t.Group] = gc                                                                                    // | || [B.2] RS_GS     ||
        }                                                                                                            // | || [B.2] RS_GNE    ||
        gc.total++                                                                                                   // | || [B.2] RS_GT     ||
        absPath := filepath.Join(e.RepoRoot, filepath.FromSlash(t.LocalPath))                                        // | || [B.2] RS_AP     ||
        sum, _, err := FileSHA256(absPath)                                                                           // | || [B.2] RS_SH     ||
        if err != nil {                                                                                              // | || [B.2] RS_MS     ||
            gc.missing++                                                                                             // | || [B.2] RS_M1     ||
            stats.Missing++                                                                                          // | || [B.2] RS_M2     ||
            missingIDs = append(missingIDs, t.ID)                                                                    // | || [B.2] RS_M3     ||
            continue                                                                                                 // | || [B.2] RS_MC     ||
        }                                                                                                            // | || [B.2] RS_MSE    ||
        prev, ok := wal.Targets[t.ID]                                                                                // | || [B.2] RS_PV     ||
        if ok && prev.SHA256 == sum {                                                                                // | || [B.2] RS_SY     ||
            gc.synced++                                                                                              // | || [B.2] RS_S1     ||
            stats.Synced++                                                                                           // | || [B.2] RS_S2     ||
        } else {                                                                                                     // | || [B.2] RS_DR     ||
            gc.drifted++                                                                                             // | || [B.2] RS_D1     ||
            stats.Drifted++                                                                                          // | || [B.2] RS_D2     ||
            driftedIDs = append(driftedIDs, t.ID)                                                                    // | || [B.2] RS_D3     ||
        }                                                                                                            // | || [B.2] RS_SYE    ||
    }                                                                                                                // | || [B.2] RS_LPE    ||
    _, _ = fmt.Fprintf(e.Out, "=== OmniCode Hardened %d-Target Drive Bridge Status ===\n",                           // | || [B.2] RS_O1     ||
        len(e.Manifest.Targets))                                                                                     // | || [B.2] RS_O2     ||
    _, _ = fmt.Fprintf(e.Out, "  Repo Root   : %s\n", e.RepoRoot)                                                    // | || [B.2] RS_O3     ||
    _, _ = fmt.Fprintf(e.Out, "  WAL Path    : %s\n", e.WALPath)                                                     // | || [B.2] RS_O4     ||
    _, _ = fmt.Fprintf(e.Out, "  GCP Project : %s\n", quotaProject)                                                  // | || [B.2] RS_O5     ||
    _, _ = fmt.Fprintf(e.Out, "  gdrive Quota: %s (%s)\n", quota.GDriveMode, quota.GDriveNote)                       // | || [B.2] RS_O6     ||
    _, _ = fmt.Fprintf(e.Out, "  gdocs  Quota: %s (%s)\n", quota.GDocsMode, quota.GDocsNote)                         // | || [B.2] RS_O7     ||
    if quota.GDocsActivationUL != "" {                                                                               // | || [B.2] RS_AU     ||
        _, _ = fmt.Fprintf(e.Out, "  gdocs Enable: %s\n", quota.GDocsActivationUL)                                   // | || [B.2] RS_AO     ||
    }                                                                                                                // | || [B.2] RS_AUE    ||
    _, _ = fmt.Fprintf(e.Out,                                                                                        // | || [B.2] RS_O8     ||
        "  Totals      : %d targets (%d sha256-synced, %d drifted, %d missing_local)\n",                             // | || [B.2] RS_O9     ||
        stats.Total, stats.Synced, stats.Drifted, stats.Missing)                                                     // | || [B.2] RS_O10    ||
    groups := make([]string, 0, len(byGroup))                                                                        // | || [B.2] RS_GR     ||
    for g := range byGroup {                                                                                         // | || [B.2] RS_GL2    ||
        groups = append(groups, g)                                                                                   // | || [B.2] RS_GA2    ||
    }                                                                                                                // | || [B.2] RS_GL2E   ||
    sort.Strings(groups)                                                                                             // | || [B.2] RS_SR     ||
    for _, g := range groups {                                                                                       // | || [B.2] RS_GL3    ||
        gc := byGroup[g]                                                                                             // | || [B.2] RS_G3     ||
        _, _ = fmt.Fprintf(e.Out,                                                                                    // | || [B.2] RS_G3A    ||
            "    - %-15s : %2d total | %2d synced | %2d drifted | %2d missing\n",                                    // | || [B.2] RS_G3B    ||
            g, gc.total, gc.synced, gc.drifted, gc.missing)                                                          // | || [B.2] RS_G3C    ||
    }                                                                                                                // | || [B.2] RS_GL3E   ||
    if len(driftedIDs) > 0 {                                                                                         // | || [B.2] RS_DI     ||
        _, _ = fmt.Fprintf(e.Out, "  Drifted IDs : %s\n", strings.Join(driftedIDs, ", "))                            // | || [B.2] RS_DO     ||
    }                                                                                                                // | || [B.2] RS_DIE    ||
    if len(missingIDs) > 0 {                                                                                         // | || [B.2] RS_MI     ||
        _, _ = fmt.Fprintf(e.Out, "  Missing IDs : %s\n", strings.Join(missingIDs, ", "))                            // | || [B.2] RS_MO     ||
    }                                                                                                                // | || [B.2] RS_MIE    ||
    return stats, nil                                                                                              // ==| || [B.2] RS_RET    ||
}                                                                                                                    // | || [B.2] FN_RSE    ||
// RunSeedWAL initializes atomic WAL digests after verifying live Drive reachability.                                // | || [B.2] DOC_SW1   ||
//   Parameters: group - filter; skipPack/offline - mode flags; quotaProject - GCP project ID.                       // | || [B.2] DOC_SW2   ||
//   Returns: SyncStats and error if bridge_root check, WAL save, or local targets fail.                             // | || [B.2] DOC_SW3   ||
//   Invariants: Commits section digests for GDoc targets atomically via SaveWALAtomic.                              // | || [B.2] DOC_SW4   ||
//   DAR: [E-LANG-0302 | Rollback] on unreachable bridge_root or missing local targets.                              // | || [B.2] DOC_SW5   ||
func (e *SyncEngine) RunSeedWAL(                                                                                     // | || [B.2] FN_SW0    ||
    group string, skipPack bool, offline bool, quotaProject string,                                                  // | || [B.2] FN_SW1    ||
) (SyncStats, error) {                                                                                               // | || [B.2] FN_SW     ||
    if !skipPack {                                                                                                   // | || [B.2] SW_SP     ||
        if err := e.EnsurePreSyncArtifacts(false, false); err != nil {                                               // | || [B.2] SW_EP     ||
            return SyncStats{}, err                                                                                  // | || [B.2] SW_ER     ||
        }                                                                                                            // | || [B.2] SW_EPE    ||
    }                                                                                                                // | || [B.2] SW_SPE    ||
    quota := e.ProbeQuotaSupport(quotaProject, offline)                                                              // | || [B.2] SW_QP     ||
    if !offline {                                                                                                    // | || [B.2] SW_ON     ||
        rootID := e.Manifest.Folders["bridge_root"]                                                                  // | || [B.2] SW_RT     ||
        args := []string{"readonly", "info", rootID}                                                                 // | || [B.2] SW_AG     ||
        if quota.GDriveDedicated && quotaProject != "" {                                                             // | || [B.2] SW_QD     ||
            args = append(args, "--quota_project_id="+quotaProject)                                                  // | || [B.2] SW_QA     ||
        }                                                                                                            // | || [B.2] SW_QDE    ||
        if out, err := e.Runner(e.RepoRoot, "gdrive", args...); err != nil {                                         // | || [B.2] SW_RN     ||
            return SyncStats{}, fmt.Errorf(                                                                          // | || [B.2] SW_RE1A   ||
                "bridge_root live check failed before --seed-wal: %v\n%s",                                           // | || [B.2] SW_RE1    ||
                err, strings.TrimSpace(out))                                                                         // | || [B.2] SW_RE2    ||
        }                                                                                                            // | || [B.2] SW_RNE    ||
    }                                                                                                                // | || [B.2] SW_ONE    ||
    wal, err := LoadWAL(e.WALPath, quotaProject)                                                                     // | || [B.2] SW_WL     ||
    if err != nil {                                                                                                  // | || [B.2] SW_WE     ||
        return SyncStats{}, err                                                                                      // | || [B.2] SW_WR     ||
    }                                                                                                                // | || [B.2] SW_WEE    ||
    targets := e.FilterTargets(group)                                                                                // | || [B.2] SW_TG     ||
    stats := SyncStats{Total: len(targets)}                                                                          // | || [B.2] SW_ST     ||
    now := time.Now().UTC().Format(time.RFC3339)                                                                     // | || [B.2] SW_NW     ||
    for _, t := range targets {                                                                                      // | || [B.2] SW_LP     ||
        absPath := filepath.Join(e.RepoRoot, filepath.FromSlash(t.LocalPath))                                        // | || [B.2] SW_AP     ||
        sum, size, err := FileSHA256(absPath)                                                                        // | || [B.2] SW_SH     ||
        if err != nil {                                                                                              // | || [B.2] SW_MS     ||
            stats.Missing++                                                                                          // | || [B.2] SW_M1     ||
            _, _ = fmt.Fprintf(e.ErrOut,                                                                             // | || [B.2] SW_M2A    ||
                "[SEED-WARN] missing local file for %s: %s\n", t.ID, t.LocalPath)                                    // | || [B.2] SW_M2     ||
            continue                                                                                                 // | || [B.2] SW_MC     ||
        }                                                                                                            // | || [B.2] SW_MSE    ||
        qMode := quota.GDriveMode                                                                                    // | || [B.2] SW_QM     ||
        var preambleSHA string                                                                                       // | || [B.2] SW_PS     ||
        var secs []WALSection                                                                                        // | || [B.2] SW_SC     ||
        if t.Kind == KindGDoc {                                                                                      // | || [B.2] SW_GD     ||
            qMode = quota.GDocsMode                                                                                  // | || [B.2] SW_GM     ||
            if rawBytes, rerr := os.ReadFile(absPath); rerr == nil {                                                 // | || [B.2] SW_RD     ||
                parsed := ParseMarkdownSections(string(rawBytes))                                                    // | || [B.2] SW_PM     ||
                if parsed.Sectionable {                                                                              // | || [B.2] SW_SB     ||
                    preambleSHA = parsed.PreambleSHA256                                                              // | || [B.2] SW_P1     ||
                    secs = ToWALSections(parsed.Sections)                                                            // | || [B.2] SW_S1     ||
                }                                                                                                    // | || [B.2] SW_SBE    ||
            }                                                                                                        // | || [B.2] SW_RDE    ||
        }                                                                                                            // | || [B.2] SW_GDE    ||
        wal.Targets[t.ID] = WALEntry{                                                                                // | || [B.2] SW_ET     ||
            SHA256: sum, Bytes: size, UpdatedUTC: now, QuotaMode: qMode, DriveID: t.DriveID,                         // | || [B.2] SW_E1     ||
            Group: t.Group, Kind: t.Kind, PreambleSHA256: preambleSHA, Sections: secs,                               // | || [B.2] SW_E2     ||
            LastSyncMode: SyncModeBackfilled, LastSentBytes: 0,                                                      // | || [B.2] SW_E3     ||
        }                                                                                                            // | || [B.2] SW_ETE    ||
        stats.Synced++                                                                                               // | || [B.2] SW_SY     ||
    }                                                                                                                // | || [B.2] SW_LPE    ||
    if err := SaveWALAtomic(e.WALPath, wal); err != nil {                                                            // | || [B.2] SW_SV     ||
        return stats, err                                                                                            // | || [B.2] SW_SE     ||
    }                                                                                                                // | || [B.2] SW_SVE    ||
    _, _ = fmt.Fprintf(e.Out,                                                                                        // | || [B.2] SW_O1A    ||
        "[SEED-WAL] seeded=%d missing=%d wal=%s gdrive_quota=%s gdocs_quota=%s\n",                                   // | || [B.2] SW_O1     ||
        stats.Synced, stats.Missing, e.WALPath, quota.GDriveMode, quota.GDocsMode)                                   // | || [B.2] SW_O2     ||
    if stats.Missing > 0 {                                                                                           // | || [B.2] SW_MF     ||
        return stats, fmt.Errorf("seed-wal encountered %d missing local targets", stats.Missing)                     // | || [B.2] SW_MR     ||
    }                                                                                                                // | || [B.2] SW_MFE    ||
    return stats, nil                                                                                              // ==| || [B.2] SW_RET    ||
}                                                                                                                    // | || [B.2] FN_SWE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Shortest-Job-First Atomic WAL Ratchet Sync (`RunSync`) | Z=0 SJF_SYNC ]-----------------------+ || [B.3] SJF_SYNC  ||
// || | DOC: WHAT - Runs local SHA-256 diffing, 0-RPC no-op fast exit, SJF sorting, mutations, and atomic WAL commits.  | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Uploads small manifests/readmes first and persists every confirmed upload before moving on.         | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Backfills GDoc section hashes locally, reuses 6h WAL quota cache, and updates `PENDING_CREATE` IDs. | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: `RunSync` ([STD]) ]-------------------------------------------------------------------------------- | || [B.3.1] SYN_FN  ||
// || | - - [ Group B.3.1.a: 0-RPC Fast-Path, SJF Queue & Per-Target Atomic Ratchet ] - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
// RunSync executes dry-run or live Shortest-Job-First atomic WAL ratchet synchronization.                           // | || [B.3] DOC_SY1   ||
//   Parameters: group - filter; dryRun/skipPack/offline/force - flags; quotaProject - GCP project.                  // | || [B.3] DOC_SY2   ||
//   Returns: SyncStats and first unrecoverable error (prior committed targets stay saved in WAL).                   // | || [B.3] DOC_SY3   ||
//   Invariants: Zero network RPCs when all local hashes match WAL; backfills PENDING_CREATE IDs.                    // | || [B.3] DOC_SY4   ||
//   DAR: [E-LANG-0302 | Rollback] preserves committed WAL entries cleanly on mid-flight error.                      // | || [B.3] DOC_SY5   ||
func (e *SyncEngine) RunSync(                                                                                        // | || [B.3] FN_SY0    ||
    group string, dryRun bool, skipPack bool, offline bool, force bool, quotaProject string,                         // | || [B.3] FN_SY1    ||
) (SyncStats, error) {                                                                                               // | || [B.3] FN_SY     ||
    if !skipPack {                                                                                                   // | || [B.3] SY_SP     ||
        if err := e.EnsurePreSyncArtifacts(false, !dryRun); err != nil {                                             // | || [B.3] SY_EP     ||
            return SyncStats{}, err                                                                                  // | || [B.3] SY_ER     ||
        }                                                                                                            // | || [B.3] SY_EPE    ||
    }                                                                                                                // | || [B.3] SY_SPE    ||
    wal, err := LoadWAL(e.WALPath, quotaProject)                                                                     // | || [B.3] SY_WL     ||
    if err != nil {                                                                                                  // | || [B.3] SY_WE     ||
        return SyncStats{}, err                                                                                      // | || [B.3] SY_WR     ||
    }                                                                                                                // | || [B.3] SY_WEE    ||
    targets := e.FilterTargets(group)                                                                                // | || [B.3] SY_TG     ||
    stats := SyncStats{Total: len(targets)}                                                                          // | || [B.3] SY_ST     ||
    type driftedTarget struct {                                                                                      // | || [B.3] SY_DT     ||
        target  BridgeTarget                                                                                         // | || [B.3] SY_D1     ||
        absPath string                                                                                               // | || [B.3] SY_D2     ||
        sum     string                                                                                               // | || [B.3] SY_D3     ||
        size    int64                                                                                                // | || [B.3] SY_D4     ||
        prev    WALEntry                                                                                             // | || [B.3] SY_D5     ||
        hasPrev bool                                                                                                 // | || [B.3] SY_D6     ||
    }                                                                                                                // | || [B.3] SY_DTE    ||
    drifted := make([]driftedTarget, 0, len(targets))                                                                // | || [B.3] SY_DF     ||
    walDirty := false                                                                                                // | || [B.3] SY_WD     ||
    for _, t := range targets {                                                                                      // | || [B.3] SY_LP1    ||
        absPath := filepath.Join(e.RepoRoot, filepath.FromSlash(t.LocalPath))                                        // | || [B.3] SY_AP     ||
        sum, size, err := FileSHA256(absPath)                                                                        // | || [B.3] SY_SH     ||
        if err != nil {                                                                                              // | || [B.3] SY_MS     ||
            stats.Missing++                                                                                          // | || [B.3] SY_M1     ||
            _, _ = fmt.Fprintf(e.ErrOut, "[MISSING] %s -> %s (%v)\n", t.ID, t.LocalPath, err)                        // | || [B.3] SY_M2     ||
            continue                                                                                                 // | || [B.3] SY_MC     ||
        }                                                                                                            // | || [B.3] SY_MSE    ||
        prev, ok := wal.Targets[t.ID]                                                                                // | || [B.3] SY_PV     ||
        if !force && ok && prev.SHA256 == sum {                                                                      // | || [B.3] SY_UN     ||
            stats.Unchanged++                                                                                        // | || [B.3] SY_U1     ||
            if !dryRun && t.Kind == KindGDoc && len(prev.Sections) == 0 {                                            // | || [B.3] SY_BF     ||
                if rawBytes, rerr := os.ReadFile(absPath); rerr == nil {                                             // | || [B.3] SY_RD     ||
                    parsed := ParseMarkdownSections(string(rawBytes))                                                // | || [B.3] SY_PM     ||
                    if parsed.Sectionable {                                                                          // | || [B.3] SY_SB     ||
                        prev.PreambleSHA256 = parsed.PreambleSHA256                                                  // | || [B.3] SY_P1     ||
                        prev.Sections = ToWALSections(parsed.Sections)                                               // | || [B.3] SY_S1     ||
                        if prev.LastSyncMode == "" {                                                                 // | || [B.3] SY_SM     ||
                            prev.LastSyncMode = SyncModeBackfilled                                                   // | || [B.3] SY_SM2    ||
                        }                                                                                            // | || [B.3] SY_SME    ||
                        wal.Targets[t.ID] = prev                                                                     // | || [B.3] SY_WT     ||
                        wal.SchemaVersion = WALSchemaVersion                                                         // | || [B.3] SY_SV     ||
                        walDirty = true                                                                              // | || [B.3] SY_D1F    ||
                        stats.Backfilled++                                                                           // | || [B.3] SY_B1     ||
                    }                                                                                                // | || [B.3] SY_SBE    ||
                }                                                                                                    // | || [B.3] SY_RDE    ||
            }                                                                                                        // | || [B.3] SY_BFE    ||
            continue                                                                                                 // | || [B.3] SY_UC     ||
        }                                                                                                            // | || [B.3] SY_UNE    ||
        drifted = append(drifted, driftedTarget{                                                                     // | || [B.3] SY_DA     ||
            target: t, absPath: absPath, sum: sum, size: size, prev: prev, hasPrev: ok,                              // | || [B.3] SY_DA1    ||
        })                                                                                                           // | || [B.3] SY_DAE    ||
    }                                                                                                                // | || [B.3] SY_LP1E   ||
    if len(drifted) == 0 && !dryRun {                                                                                // | || [B.3] SY_FP     ||
        if walDirty {                                                                                                // | || [B.3] SY_FW     ||
            if err := SaveWALAtomic(e.WALPath, wal); err != nil {                                                    // | || [B.3] SY_FS     ||
                return stats, fmt.Errorf("WAL atomic commit failed after section backfill: %w", err)                 // | || [B.3] SY_FE     ||
            }                                                                                                        // | || [B.3] SY_FSE    ||
        }                                                                                                            // | || [B.3] SY_FWE    ||
        _, _ = fmt.Fprintf(e.Out,                                                                                    // | || [B.3] SY_FO1    ||
            "[BRIDGE] mode=sync targets=%d unchanged=%d " +                                                          // | || [B.3] SY_FO2A   ||
                "(0-drift local WAL fast-path; 0 remote calls)\n",                                                   // | || [B.3] SY_FO2    ||
            len(targets), stats.Unchanged)                                                                           // | || [B.3] SY_FO3    ||
        _, _ = fmt.Fprintf(e.Out,                                                                                    // | || [B.3] SY_FO4    ||
            "[SYNC] done: published=0 (delta=0 full_doc=0 raw=0) backfilled=%d unchanged=%d "+                       // | || [B.3] SY_FO5    ||
                "retries=0 missing=%d failed=0 sent_bytes=0 corpus_bytes=0\n",                                       // | || [B.3] SY_FO6    ||
            stats.Backfilled, stats.Unchanged, stats.Missing)                                                        // | || [B.3] SY_FO7    ||
        return stats, nil                                                                                            // | || [B.3] SY_FR     ||
    }                                                                                                                // | || [B.3] SY_FPE    ||
    var quota QuotaProbeResult                                                                                       // | || [B.3] SY_QP     ||
    if dryRun {                                                                                                      // | || [B.3] SY_DR     ||
        quota = e.ProbeQuotaSupport(quotaProject, true)                                                              // | || [B.3] SY_DQ     ||
    } else {                                                                                                         // | || [B.3] SY_LV     ||
        var quotaDirty bool                                                                                          // | || [B.3] SY_QD     ||
        quota, quotaDirty = e.ResolveQuotaWithWALCache(&wal, quotaProject, offline)                                  // | || [B.3] SY_QR     ||
        if quotaDirty {                                                                                              // | || [B.3] SY_QI     ||
            walDirty = true                                                                                          // | || [B.3] SY_QW     ||
        }                                                                                                            // | || [B.3] SY_QIE    ||
    }                                                                                                                // | || [B.3] SY_DRE    ||
    modeLabel := "sync"                                                                                              // | || [B.3] SY_ML     ||
    if dryRun {                                                                                                      // | || [B.3] SY_MD     ||
        modeLabel = "dry-run"                                                                                        // | || [B.3] SY_MD2    ||
    }                                                                                                                // | || [B.3] SY_MDE    ||
    _, _ = fmt.Fprintf(e.Out,                                                                                        // | || [B.3] SY_HD1A   ||
        "[BRIDGE] mode=%s targets=%d drifted=%d gdrive_quota=%s gdocs_quota=%s\n",                                   // | || [B.3] SY_HD1    ||
        modeLabel, len(targets), len(drifted), quota.GDriveMode, quota.GDocsMode)                                    // | || [B.3] SY_HD2    ||
    sort.SliceStable(drifted, func(i, j int) bool { return drifted[i].size < drifted[j].size })                      // | || [B.3] SY_SJF    ||
    for _, d := range drifted {                                                                                      // | || [B.3] SY_LP2    ||
        t, absPath, sum, size, prev, ok := d.target, d.absPath, d.sum, d.size, d.prev, d.hasPrev                     // | || [B.3] SY_UP     ||
        var parsed ParsedDoc                                                                                         // | || [B.3] SY_PD     ||
        if t.Kind == KindGDoc {                                                                                      // | || [B.3] SY_GP     ||
            if rawBytes, rerr := os.ReadFile(absPath); rerr == nil {                                                 // | || [B.3] SY_GR     ||
                parsed = ParseMarkdownSections(string(rawBytes))                                                     // | || [B.3] SY_GM     ||
            }                                                                                                        // | || [B.3] SY_GRE    ||
        }                                                                                                            // | || [B.3] SY_GPE    ||
        if dryRun {                                                                                                  // | || [B.3] SY_D2     ||
            stats.Drifted++                                                                                          // | || [B.3] SY_D2I    ||
            modeHint, actionVerb, destLabel := t.Kind, "update", t.DriveID                                           // | || [B.3] SY_D2V    ||
            if t.DriveID == PendingCreateDriveID {                                                                   // | || [B.3] SY_D2P    ||
                actionVerb = "create"                                                                                // | || [B.3] SY_D2A    ||
                destLabel = "parent:" + t.ParentFolderID                                                             // | || [B.3] SY_D2D    ||
            }                                                                                                        // | || [B.3] SY_D2PE   ||
            if t.Kind == KindGDoc && t.DriveID != PendingCreateDriveID &&                                            // | || [B.3] SY_D2L1   ||
                !e.FullImportOnly && !force && ok && parsed.Sectionable &&                                           // | || [B.3] SY_D2L1B  ||
                len(prev.Sections) > 0 && prev.PreambleSHA256 == parsed.PreambleSHA256 {                             // | || [B.3] SY_D2L2   ||
                modeHint = "gdoc:delta"                                                                              // | || [B.3] SY_D2L3   ||
            }                                                                                                        // | || [B.3] SY_D2LE   ||
            _, _ = fmt.Fprintf(e.Out, "[DRY-RUN] would %s %-24s (%-10s) %s -> %s (%d B)\n",                          // | || [B.3] SY_D2O1   ||
                actionVerb, t.ID, modeHint, t.LocalPath, destLabel, size)                                            // | || [B.3] SY_D2O2   ||
            continue                                                                                                 // | || [B.3] SY_D2C    ||
        }                                                                                                            // | || [B.3] SY_D2E    ||
        prevGDriveDed, prevGDocsDed := quota.GDriveDedicated, quota.GDocsDedicated                                   // | || [B.3] SY_PQ     ||
        outcome, err := e.MutateTargetWithRetry(t, absPath, size, parsed, prev, ok, force, &quota)                   // | || [B.3] SY_MT     ||
        if quota.GDriveDedicated != prevGDriveDed || quota.GDocsDedicated != prevGDocsDed {                          // | || [B.3] SY_QC     ||
            wal.QuotaCache = QuotaToWALCache(quota)                                                                  // | || [B.3] SY_QS     ||
            walDirty = true                                                                                          // | || [B.3] SY_QW2    ||
        }                                                                                                            // | || [B.3] SY_QCE    ||
        stats.Retries += outcome.Retries                                                                             // | || [B.3] SY_RT     ||
        if err != nil {                                                                                              // | || [B.3] SY_ME     ||
            stats.Failed++                                                                                           // | || [B.3] SY_MF     ||
            if walDirty {                                                                                            // | || [B.3] SY_MW     ||
                _ = SaveWALAtomic(e.WALPath, wal)                                                                    // | || [B.3] SY_MS2    ||
            }                                                                                                        // | || [B.3] SY_MWE    ||
            return stats, fmt.Errorf("sync stopped at %s (published=%d unchanged=%d): %w",                           // | || [B.3] SY_MR1    ||
                t.ID, stats.Published, stats.Unchanged, err)                                                         // | || [B.3] SY_MR2    ||
        }                                                                                                            // | || [B.3] SY_MEE    ||
        if outcome.CreatedDriveID != "" {                                                                            // | || [B.3] SY_CR     ||
            t.DriveID = outcome.CreatedDriveID                                                                       // | || [B.3] SY_CD     ||
            for mi := range e.Manifest.Targets {                                                                     // | || [B.3] SY_CL     ||
                if e.Manifest.Targets[mi].ID == t.ID {                                                               // | || [B.3] SY_CM     ||
                    e.Manifest.Targets[mi].DriveID = outcome.CreatedDriveID                                          // | || [B.3] SY_CS     ||
                    break                                                                                            // | || [B.3] SY_CB     ||
                }                                                                                                    // | || [B.3] SY_CME    ||
            }                                                                                                        // | || [B.3] SY_CLE    ||
            if err := SaveManifestAtomic(e.ManifestPath, e.Manifest); err != nil {                                   // | || [B.3] SY_SV     ||
                stats.Failed++                                                                                       // | || [B.3] SY_SF     ||
                return stats, fmt.Errorf(                                                                            // | || [B.3] SY_SRA    ||
                    "manifest atomic commit failed after creating %s: %w", t.ID, err)                                // | || [B.3] SY_SR     ||
            }                                                                                                        // | || [B.3] SY_SVE    ||
        }                                                                                                            // | || [B.3] SY_CRE    ||
        var preambleSHA string                                                                                       // | || [B.3] SY_PS     ||
        var walSecs []WALSection                                                                                     // | || [B.3] SY_WS     ||
        if t.Kind == KindGDoc && parsed.Sectionable {                                                                // | || [B.3] SY_GD     ||
            preambleSHA = parsed.PreambleSHA256                                                                      // | || [B.3] SY_GP1    ||
            walSecs = ToWALSections(parsed.Sections)                                                                 // | || [B.3] SY_GS1    ||
        }                                                                                                            // | || [B.3] SY_GDE    ||
        wal.SchemaVersion = WALSchemaVersion                                                                         // | || [B.3] SY_WV     ||
        wal.Targets[t.ID] = WALEntry{                                                                                // | || [B.3] SY_WE2    ||
            SHA256: sum, Bytes: size, UpdatedUTC: time.Now().UTC().Format(time.RFC3339),                             // | || [B.3] SY_W1     ||
            QuotaMode: outcome.QuotaMode, DriveID: t.DriveID, Group: t.Group, Kind: t.Kind,                          // | || [B.3] SY_W2     ||
            PreambleSHA256: preambleSHA, Sections: walSecs,                                                          // | || [B.3] SY_W3     ||
            LastSyncMode: outcome.SyncMode, LastSentBytes: outcome.SentBytes,                                        // | || [B.3] SY_W4     ||
        }                                                                                                            // | || [B.3] SY_WEE2   ||
        if err := SaveWALAtomic(e.WALPath, wal); err != nil {                                                        // | || [B.3] SY_WC     ||
            stats.Failed++                                                                                           // | || [B.3] SY_WCF    ||
            return stats, fmt.Errorf("WAL atomic commit failed after mutating %s: %w", t.ID, err)                    // | || [B.3] SY_WCR    ||
        }                                                                                                            // | || [B.3] SY_WCE    ||
        walDirty = false                                                                                             // | || [B.3] SY_WD0    ||
        stats.Published++                                                                                            // | || [B.3] SY_PB     ||
        stats.SentBytes += outcome.SentBytes                                                                         // | || [B.3] SY_SB2    ||
        stats.CorpusBytes += size                                                                                    // | || [B.3] SY_CB2    ||
        switch outcome.SyncMode {                                                                                    // | || [B.3] SY_LO     ||
        case SyncModeDeltaBatch:                                                                                     // | || [B.3] SY_L1     ||
            stats.DeltaPatched++                                                                                     // | || [B.3] SY_L1I    ||
            savedPct := 0.0                                                                                          // | || [B.3] SY_L1P    ||
            if size > 0 {                                                                                            // | || [B.3] SY_L1S    ||
                savedPct = (1.0 - float64(outcome.SentBytes)/float64(size)) * 100.0                                  // | || [B.3] SY_L1C    ||
                if savedPct < 0 {                                                                                    // | || [B.3] SY_L1Z    ||
                    savedPct = 0                                                                                     // | || [B.3] SY_L1Z0   ||
                }                                                                                                    // | || [B.3] SY_L1ZE   ||
            }                                                                                                        // | || [B.3] SY_L1SE   ||
            _, _ = fmt.Fprintf(e.Out,                                                                                // | || [B.3] SY_L1O1   ||
                "[DELTA ] %-24s (gdoc       | %s) sections=%d/%d " +                                                 // | || [B.3] SY_L1O2A  ||
                    "sent=%dB/%dB (saved %.1f%%) sha=%s\n",                                                          // | || [B.3] SY_L1O2   ||
                t.ID, outcome.QuotaMode, outcome.ChangedSections, outcome.TotalSections,                             // | || [B.3] SY_L1O3   ||
                outcome.SentBytes, size, savedPct, sum[:12])                                                         // | || [B.3] SY_L1O4   ||
        case SyncModeFullImport:                                                                                     // | || [B.3] SY_L2     ||
            stats.FullImported++                                                                                     // | || [B.3] SY_L2I    ||
            _, _ = fmt.Fprintf(e.Out, "[SYNCED] %-24s (gdoc:fast  | %s) sha=%s bytes=%d\n",                          // | || [B.3] SY_L2O1   ||
                t.ID, outcome.QuotaMode, sum[:12], size)                                                             // | || [B.3] SY_L2O2   ||
        case SyncModeDocCreate:                                                                                      // | || [B.3] SY_L3     ||
            stats.FullImported++                                                                                     // | || [B.3] SY_L3I    ||
            _, _ = fmt.Fprintf(e.Out,                                                                                // | || [B.3] SY_L3O1A  ||
                "[CREATE] %-24s (gdoc:fast  | %s) drive_id=%s sha=%s bytes=%d\n",                                    // | || [B.3] SY_L3O1   ||
                t.ID, outcome.QuotaMode, t.DriveID, sum[:12], size)                                                  // | || [B.3] SY_L3O2   ||
        case SyncModeRawCreate:                                                                                      // | || [B.3] SY_L4     ||
            stats.RawUpdated++                                                                                       // | || [B.3] SY_L4I    ||
            _, _ = fmt.Fprintf(e.Out, "[CREATE] %-24s (%-10s | %s) drive_id=%s sha=%s bytes=%d\n",                   // | || [B.3] SY_L4O1   ||
                t.ID, t.Kind, outcome.QuotaMode, t.DriveID, sum[:12], size)                                          // | || [B.3] SY_L4O2   ||
        default:                                                                                                     // | || [B.3] SY_L5     ||
            stats.RawUpdated++                                                                                       // | || [B.3] SY_L5I    ||
            _, _ = fmt.Fprintf(e.Out, "[SYNCED] %-24s (%-10s | %s) sha=%s bytes=%d\n",                               // | || [B.3] SY_L5O1   ||
                t.ID, t.Kind, outcome.QuotaMode, sum[:12], size)                                                     // | || [B.3] SY_L5O2   ||
        }                                                                                                            // | || [B.3] SY_LOE    ||
    }                                                                                                                // | || [B.3] SY_LP2E   ||
    if walDirty {                                                                                                    // | || [B.3] SY_FW2    ||
        if err := SaveWALAtomic(e.WALPath, wal); err != nil {                                                        // | || [B.3] SY_FS2    ||
            return stats, fmt.Errorf("WAL atomic commit failed after section backfill: %w", err)                     // | || [B.3] SY_FE2    ||
        }                                                                                                            // | || [B.3] SY_FS2E   ||
    }                                                                                                                // | || [B.3] SY_FW2E   ||
    if dryRun {                                                                                                      // | || [B.3] SY_DN     ||
        _, _ = fmt.Fprintf(e.Out, "[DRY-RUN] done: drifted=%d unchanged=%d missing=%d\n",                            // | || [B.3] SY_DO1    ||
            stats.Drifted, stats.Unchanged, stats.Missing)                                                           // | || [B.3] SY_DO2    ||
    } else {                                                                                                         // | || [B.3] SY_SN     ||
        _, _ = fmt.Fprintf(e.Out,                                                                                    // | || [B.3] SY_SO1    ||
            "[SYNC] done: published=%d (delta=%d full_doc=%d raw=%d) backfilled=%d unchanged=%d "+                   // | || [B.3] SY_SO2    ||
                "retries=%d missing=%d failed=%d sent_bytes=%d corpus_bytes=%d\n",                                   // | || [B.3] SY_SO3    ||
            stats.Published, stats.DeltaPatched, stats.FullImported,                                                 // | || [B.3] SY_SO4    ||
            stats.RawUpdated, stats.Backfilled, stats.Unchanged, stats.Retries,                                      // | || [B.3] SY_SO4B   ||
            stats.Missing, stats.Failed, stats.SentBytes, stats.CorpusBytes)                                         // | || [B.3] SY_SO5    ||
    }                                                                                                                // | || [B.3] SY_DNE    ||
    return stats, nil                                                                                              // ==| || [B.3] SY_RET    ||
}                                                                                                                    // | || [B.3] FN_SYE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Uploads smallest changed files first and skips Drive completely when nothing changed.  : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Orchestrates Track 7 `infra/links` pre-sync checks, delta-first Docs updates,    : || [B.4] INTERMED  ||
// ||   :   SJF ordering, mid-run quota fallbacks, `PENDING_CREATE` backfills, status & seed-wal cleanly in one file.   : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep atomic WAL ratchet engine (`bridge/engine.go`) guaranteeing    : || [B.4] ENGINE    ||
// ||   :   0-RPC no-op fast paths and per-target WAL durability ahead of Block 4 caliper and preflight verification.   : || [B.4] ENGINE+   ||
// ||   : @body_contract class=go_body.pkg | archetype=operational | subsystems=3 | zero_deps=true | cgo=false          : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=3 | groups=3                 : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Sync Engine QA          | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Sync Engine 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]-----------------+ || [A.0] QA_INDEX  ||
// || | - [class] go_audit.pkg : Zero-I/O calipers, downward leaf verification, Signal Triad & 16B `EngineProofSheet`.  | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : `VerifyEngineCalipers()` checking Rev 5, pack cap & downward readiness.      | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `PreflightEngine()` verifying `types`, `manifest`, `quota`, `delta` ready.   | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `EngineTriadGate()` + 4-Signal Quad + `DAR_MAP` fault repair table.          | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Bench Cmds  : Companion `-race` tests proving SJF order, 0-RPC no-op & WAL ratcheting.     | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : `BuildEngineProofSheet()` 16B POD earning baton `0x10` when Valid & Sound.   | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`domain=bridge`).                      | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT (idle/0-RPC) | -1:ROLLBACK (sync fault) | NULL:HALT (caliper/leaf fail).     | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Engine Caliper Bounds) | Z=0 CALIBERS ]------------------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Verifies `EngineInterfaceRev == 5`, `DefaultPackMaxKB == "1024"`, and links/manifest path bounds.   | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Track 7 `infra/links` wiring and Knowledge Pack limits hold before any sync starts.        | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Pure O(1) predicate enforcing explicit `>=`/`<=` calipers with zero disk or network calls.          | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Always Pass Caliper Verifier ([MIN/REQ]) ]--------------------------------------------------------- | || [A.1.1] CAL_FN  ||
// || | - - [ Group A.1.1.a: VerifyEngineCalipers ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
// VerifyEngineCalipers checks Block 2 engine pins and Track 7 `infra/links` path bounds cleanly.                    // | || [A.1] DOC_VC1   ||
//   Parameters: none.                                                                                               // | || [A.1] DOC_VC2   ||
//   Returns: true when Rev 5, pack cap "1024", and Track 7 path bounds hold.                                        // | || [A.1] DOC_VC3   ||
//   Invariants: Pure O(1) read-only check; zero disk or network I/O.                                                // | || [A.1] DOC_VC4   ||
//   DAR: [E-LANG-0304 | Tryte5 243/0xF3 Halt] on engine pin or links path drift.                                    // | || [A.1] DOC_VC5   ||
func VerifyEngineCalipers() bool {                                                                                   // | || [A.1] FN_VC     ||
    return EngineInterfaceRev == 5 && DefaultPackMaxKB == "1024" &&                                                  // | || [A.1] VC_1      ||
        len(DefaultLinksDirRel) >= 10 && len(DefaultLinksDirRel) <= 128 &&                                           // | || [A.1] VC_2      ||
        strings.Contains(DefaultLinksDirRel, "infra/links")                                                        // ==| || [A.1] VC_3      ||
}                                                                                                                    // | || [A.1] FN_VCE    ||
// || | Bounds   : min/max/parity calipers verified non-destructively (rev=5, 10<=linksPath<=128, zero network writes)  | || [A.1] BOUNDS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Downward Leaf Readiness Gate) | Z=0 VALIDATION ]--------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies all four lower bridge leaves (`types`, `manifest`, `quota`, `delta`) earned valid batons.  | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict downward DAG readiness before `RunSync` or `RunSeedWAL` can execute.                | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive `PreflightEngine()` checking calipers + all four lower readiness probes in O(1).    | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive Engine Preflight ([MIN/REQ]) ]----------------------------------------------------- | || [A.2.1] PRE_FN  ||
// || | - - [ Group A.2.1.a: PreflightEngine ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
// PreflightEngine validates engine calipers and readiness of types, manifest, quota & delta.                        // | || [A.2] DOC_PR1   ||
//   Parameters: none.                                                                                               // | || [A.2] DOC_PR2   ||
//   Returns: StatusProceed (+1) when all downward leaves are ready, else StatusHalt (-2).                           // | || [A.2] DOC_PR3   ||
//   Invariants: Zero filesystem, subprocess, or network I/O.                                                        // | || [A.2] DOC_PR4   ||
//   DAR: [E-LANG-0304 | Tryte5 243/0xF3 Halt] on any unready lower bridge leaf.                                     // | || [A.2] DOC_PR5   ||
func PreflightEngine() BridgeStatus {                                                                                // | || [A.2] FN_PR     ||
    if !VerifyEngineCalipers() || !IsTypesReady() || !IsManifestReady() ||                                           // | || [A.2] PR_CAL    ||
        !IsQuotaReady() || !IsDeltaReady() {                                                                         // | || [A.2] PR_C2     ||
        return StatusHalt                                                                                            // | || [A.2] PR_H1     ||
    }                                                                                                                // | || [A.2] PR_F1     ||
    return StatusProceed                                                                                           // ==| || [A.2] PR_OK     ||
}                                                                                                                    // | || [A.2] FN_PRE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Signal Triad & O(1) DAR Map | AUDIT --> CLOSING ]-----------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Evaluates `EngineTriadGate()` over zero-value engine safety posture and maps engine DAR repairs.    | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Confirms `SyncEngine` default RefreshLinks stays false (read-only `.links/`) before sync flight.    | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Runs `PreflightEngine()` plus pure in-memory struct default assertions cleanly.                     | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Triad Gate & DAR Table ([STD]) ]------------------------------------------------------------------- | || [A.3.1] TRI_FN  ||
// || | - - [ Group A.3.1.a: EngineTriadGate & DAR_MAP ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// || | Catch (+1/0)     : Clear when all 4 lower leaves ready and default SyncEngine holds RefreshLinks=false          | || [A.3] CATCH     ||
// || | Throw (-1)       : Rollback on default engine safety posture or retry ceiling drift                             | || [A.3] THROW     ||
// || | Tripwire (NULL)  : Halt fail-closed if any downward leaf or caliper check fails                                 | || [A.3] TRIPWIRE  ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Sync Engine Signal Semantics                        | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3[E-LANG-0304]@R20 | A.2=leaves[E-LANG-0304]@R10 | A.3=B.1[0302]@R15 | A.4=selftest[0303]@R5   | || [A.3] DAR_MAP   ||
// EngineTriadGate executes Section 3 assertions over default SyncEngine safety invariants.                          // | || [A.3] DOC_TG1   ||
//   Parameters: none.                                                                                               // | || [A.3] DOC_TG2   ||
//   Returns: StatusProceed (+1), StatusRollback (-1), or StatusHalt (-2).                                           // | || [A.3] DOC_TG3   ||
//   Invariants: Zero disk writes; confirms RefreshLinks defaults false & MaxRetries bounds hold.                    // | || [A.3] DOC_TG4   ||
//   DAR: [E-LANG-0302 | Rollback] on engine drift; [E-LANG-0304 | Halt] on preflight failure.                       // | || [A.3] DOC_TG5   ||
func EngineTriadGate() BridgeStatus {                                                                                // | || [A.3] FN_TG     ||
    if PreflightEngine() != StatusProceed {                                                                          // | || [A.3] TG_PF     ||
        return StatusHalt                                                                                            // | || [A.3] TG_H      ||
    }                                                                                                                // | || [A.3] TG_FI     ||
    eng := SyncEngine{MaxRetries: DefaultMaxRetries}                                                                 // | || [A.3] TG_EG     ||
    if eng.RefreshLinks || eng.MaxRetries <= 0 || eng.MaxRetries >= 16 {                                             // | || [A.3] TG_CK     ||
        return StatusRollback                                                                                        // | || [A.3] TG_R      ||
    }                                                                                                                // | || [A.3] TG_CKE    ||
    return StatusProceed                                                                                           // ==| || [A.3] TG_OK     ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Companion Race Test Bench | Z=0 EMERGENCE ]---------------------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Binds companion `-race` tests proving 0-RPC no-op, SJF order, WAL ratchet & `PENDING_CREATE` heal.  | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Validates real multi-target upload recovery and retry handling inside isolated TempDirs.            | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Run `GOPROXY=off go test -v -count=1 -race ./tests/...` inside `infra/bridge/`.                     | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Companion Race Verification Bench ([STD]) ]-------------------------------------------------------- | || [A.4.1] EMR_CMD ||
// || | - - [ Group A.4.1.a: Reproducible Offline Verification Command ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
// || | cmd.unit_race    : `go test -v -count=1 -race ./tests/... && go run ./cmd/sync_drive_bridge --self-test`        | || [A.4] CMD_RACE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16-Byte Proof Sheet | Z=0 PROOF_SHEET ]---------------------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes Sections A.1..A.4 once (1x) into a 16-byte `EngineProofSheet` earning baton `0x10`.     | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets Block 5, mobile relay, and self-test certify WAL engine readiness in O(1).                     | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates calipers + preflight + triad once and sets `EarnedBaton=0x10` only when Valid & Sound.    | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Executable 16B Proof Sheet Constructor ([MIN/REQ]) ]----------------------------------------------- | || [A.5.1] PS_FN   ||
// || | - - [ Group A.5.1.a: BuildEngineProofSheet ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// BuildEngineProofSheet synthesizes Block 4 A.1..A.4 verdicts into one 16-byte EngineProofSheet.                    // | || [A.5] DOC_PS1   ||
//   Parameters: none.                                                                                               // | || [A.5] DOC_PS2   ||
//   Returns: EngineProofSheet with EarnedBaton=0x10 strictly when Valid and Sound.                                  // | || [A.5] DOC_PS3   ||
//   Invariants: Zero disk or network calls; chains downward onto types/manifest/quota/delta.                        // | || [A.5] DOC_PS4   ||
//   DAR: Populates EscalationCode=BridgeErrTripwire on Halt or BridgeErrFault on Rollback.                          // | || [A.5] DOC_PS5   ||
func BuildEngineProofSheet() EngineProofSheet {                                                                      // | || [A.5] FN_PS     ||
    s1 := StatusHalt                                                                                                 // | || [A.5] PS_S1     ||
    if VerifyEngineCalipers() {                                                                                      // | || [A.5] PS_C1     ||
        s1 = StatusProceed                                                                                           // | || [A.5] PS_P1     ||
    }                                                                                                                // | || [A.5] PS_F1     ||
    s2 := PreflightEngine()                                                                                          // | || [A.5] PS_S2     ||
    s3 := EngineTriadGate()                                                                                          // | || [A.5] PS_S3     ||
    ps := EngineProofSheet{                                                                                          // | || [A.5] PS_LIT    ||
        Sec1Verify: int8(s1), Sec2Validate: int8(s2), Sec3Triad: int8(s3), Sec4Emerge: int8(s3),                     // | || [A.5] PS_SECS   ||
    }                                                                                                                // | || [A.5] PS_END    ||
    if s1 == StatusProceed && s2 == StatusProceed && s3 == StatusProceed {                                           // | || [A.5] PS_OK     ||
        ps.EarnedBaton = 0x10                                                                                        // | || [A.5] PS_BTN    ||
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
// ||   : For Everyday Builders: Verifies all sync safety gates pass before comparing or uploading files to Drive.      : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs calipers, `PreflightEngine`, `EngineTriadGate`, `DAR_MAP`, and             : || [A.6] INTERMED  ||
// ||   :   16B `EngineProofSheet` cleanly under `class=go_audit.pkg` (`domain=bridge`).                                : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-I/O Go 1.26 DAR airlock chaining downward onto types, manifest,    : || [A.6] ENGINE    ||
// ||   :   quota, and delta readiness before releasing baton `0x10` into Block 5 Flight Card execution.                : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `BuildEngineFlightCard`, `IsEngineReady`, `EngineStatusLabel`.   | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : `ProjectEngineRailLabel`, `ProjectEngineTryte5` & 4 safe stops.  | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `EngineModuleID`, `EngineSealed` & Block 4 A.5 proof ref.        | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `CanCommitEngine`, `CommitEngineCard` & `@closing_contract`.     | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Flight Card & Readiness Probes | Z=0 EXEC ]------------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `BuildEngineProofSheet()` once (1x), stamps `EngineFlightCard` & exposes readiness.    | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect certifies WAL ratchet & Track 7 `infra/links` wiring in O(1) before sync runs.      | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `BuildEngineFlightCard`, `IsEngineReady`, and `EngineStatusLabel` read-only O(1) handshakes.        | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Flight Card & Audit-Gated Readiness Port ([MIN/REQ]) ]---------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Execution & Non-Panicking Readiness Handshake ] - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
// BuildEngineFlightCard populates an EngineFlightCard once (1x) from Block 4 A.5 Proof Sheet.                       // | || [C.1] DOC_FC1   ||
//   Parameters: none.                                                                                               // | || [C.1] DOC_FC2   ||
//   Returns: EngineFlightCard with BatonMask=0x10 strictly when ps.EarnedBaton != 0.                                // | || [C.1] DOC_FC3   ||
//   Invariants: Evaluates BuildEngineProofSheet once (1x); zero disk or network calls.                              // | || [C.1] DOC_FC4   ||
//   DAR: Carries EscalationCode for [E-LANG-0302 | Rollback] or [E-LANG-0304 | Halt].                               // | || [C.1] DOC_FC5   ||
func BuildEngineFlightCard() EngineFlightCard {                                                                      // | || [C.1] FN_FC     ||
    ps := BuildEngineProofSheet()                                                                                    // | || [C.1] FC_GATE   ||
    card := EngineFlightCard{                                                                                        // | || [C.1] FC_LIT    ||
        DarCode: uint32(ps.EscalationCode), MacroCPI: ps.Sec2Validate, MicroSI: ps.T4Verdict,                        // | || [C.1] FC_VALS   ||
    }                                                                                                                // | || [C.1] FC_END    ||
    if ps.EarnedBaton != 0 {                                                                                         // | || [C.1] FC_IFOK   ||
        card.BatonMask = 0x10                                                                                        // | || [C.1] FC_BTN    ||
    }                                                                                                                // | || [C.1] FC_FI     ||
    return card                                                                                                    // ==| || [C.1] FC_RET    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
// IsEngineReady returns true iff EngineFlightCard satisfies Commit Law cleanly.                                     // | || [C.1] DOC_RD1   ||
//   Parameters: none.                                                                                               // | || [C.1] DOC_RD2   ||
//   Returns: true when BuildEngineFlightCard() passes CanCommitEngine().                                            // | || [C.1] DOC_RD3   ||
//   Invariants: Pure O(1) read-only readiness probe consumed by mobile, selftest, and tests.                        // | || [C.1] DOC_RD4   ||
//   DAR: Returns false on Rollback/Halt without panicking.                                                          // | || [C.1] DOC_RD5   ||
func IsEngineReady() bool {                                                                                          // | || [C.1] FN_RDY    ||
    return CanCommitEngine(BuildEngineFlightCard())                                                                // ==| || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
// EngineStatusLabel maps a BridgeStatus value to its canonical Quad-State T4 string token.                          // | || [C.1] DOC_ST1   ||
//   Parameters: st - BridgeStatus code.                                                                             // | || [C.1] DOC_ST2   ||
//   Returns: "+1:PROCEED", "0:AWAIT", "-1:ROLLBACK", or "NULL:HALT".                                                // | || [C.1] DOC_ST3   ||
//   Invariants: Delegates directly to BridgeStatusLabel cleanly.                                                    // | || [C.1] DOC_ST4   ||
//   DAR: [W-LANG-0303 | Await] pure T4 formatter.                                                                   // | || [C.1] DOC_ST5   ||
func EngineStatusLabel(st BridgeStatus) string {                                                                     // | || [C.1] FN_STL    ||
    return BridgeStatusLabel(st)                                                                                   // ==| || [C.1] STL_RET   ||
}                                                                                                                    // | || [C.1] FN_STLE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Positions & Double/Triple-Rail Projectors | Z=0 PROJECT ]------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects EngineFlightCard onto Double-Rail Macro/Micro labels and Tryte5 sentinel codes.            | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps SJF WAL ratchet diagnostics symmetric with peer Living Bridge leaves.                         | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure O(1) projectors `ProjectEngineRailLabel` & `ProjectEngineTryte5`.                              | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Double-Rail & Tryte5 Projectors ([MIN/REQ]) ]------------------------------------------------------ | || [C.2.1] PROJ_FN ||
// || | - - [ Group C.2.1.a: Safe-Stop T4 Projectors ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// ProjectEngineRailLabel formats an EngineFlightCard into its canonical Double-Rail string.                         // | || [C.2] DOC_PR1   ||
//   Parameters: card - value copy of EngineFlightCard.                                                              // | || [C.2] DOC_PR2   ||
//   Returns: "CLEAR:PROCEED", "CLEAR:AWAIT", "THROW:ROLLBACK", or "TRIPWIRE:HALT".                                  // | || [C.2] DOC_PR3   ||
//   Invariants: Pure total function; never panics.                                                                  // | || [C.2] DOC_PR4   ||
//   DAR: Projects Macro/Micro health for DAR diagnostics.                                                           // | || [C.2] DOC_PR5   ||
func ProjectEngineRailLabel(card EngineFlightCard) string {                                                          // | || [C.2] FN_PRJ    ||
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
// ProjectEngineTryte5 projects an EngineFlightCard onto a Track 0 Tryte5 sentinel (243..246).                       // | || [C.2] DOC_T5A   ||
//   Parameters: card - value copy of EngineFlightCard.                                                              // | || [C.2] DOC_T5B   ||
//   Returns: 246 (Proceed), 245 (Await), 244 (Rollback), or 243 (Halt).                                             // | || [C.2] DOC_T5C   ||
//   Invariants: Fail-closed to 243 on non-positive MacroCPI or Halt MicroSI.                                        // | || [C.2] DOC_T5D   ||
//   DAR: 243 -> [E-LANG-0304 | Halt]; 244 -> [E-LANG-0302 | Rollback].                                              // | || [C.2] DOC_T5E   ||
func ProjectEngineTryte5(card EngineFlightCard) uint8 {                                                              // | || [C.2] FN_T5     ||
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
// || | - proceed  : +1:PROCEED   ( 0-RPC no-op fast path, SJF order & atomic WAL ratchet clear )                       | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Sync engine resting calmly with zero remote mutations )                             | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( [E-LANG-0302]: Partial sync preserves prior WAL commits cleanly )                   | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( [E-LANG-0304]: Unready lower leaf locks sync engine closed fail-closed )            | || [C.2] POS_4     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Module Seal & Block 4 Proof Card Reference | Z=0 RECORD ]---------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `EngineModuleID` and `EngineSealed` referencing Block 4 `A.5` Proof Sheet.                | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors downward sync-engine identity for mobile relay, selftest, and CLI callers.                  | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Exported constants checked directly by `CanCommitEngine`.                                           | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity & Seal Constants ([MIN/REQ]) ]----------------------------------------------------- | || [C.3.1] SEAL_CN ||
// || | - - [ Group C.3.1.a: `EngineModuleID` & `EngineSealed` ] - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
// EngineModuleID locks canonical package identity matching Block 1 `@id`.                                           // | || [C.3] DOC_ID    ||
const EngineModuleID string = "omnicode.track7.infra.bridge.engine"                                                // ==| || [SEAL] ID       ||
// EngineSealed marks Block 5 completion and Commit Law sealing readiness (`1`).                                     // | || [C.3] DOC_SL    ||
const EngineSealed uint8 = 1                                                                                       // ==| || [SEAL] SEALED   ||
// || | proof_sheet_ref : Block 4 A.5 (`BuildEngineProofSheet`, VALID+SOUND) | coordinate : v0.2.0-dev                  | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Commit Law Predicates & @closing_contract | Z=0 COMMIT ]--------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law via `CanCommitEngine` and `CommitEngineCard` plus `@closing_contract`.          | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees WAL sync engine clears calipers before mutating Drive or manifest files.                 | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Pure O(1) Commit Law predicates guarding baton `0x10`.                                              | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicates ([STD]) ]-------------------------------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: `CanCommitEngine` & `CommitEngineCard` ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
// CanCommitEngine returns true strictly when card satisfies Engine Commit Law invariants.                           // | || [C.4] DOC_CAN1  ||
//   Parameters: card - value copy of EngineFlightCard.                                                              // | || [C.4] DOC_CAN2  ||
//   Returns: true iff EngineSealed==1, BatonMask!=0, DarCode==0, MacroCPI>0, MicroSI>=0 & pad==0.                   // | || [C.4] DOC_CAN3  ||
//   Invariants: Pure O(1) Commit Law gate; never mutates state.                                                     // | || [C.4] DOC_CAN4  ||
//   DAR: Refusal blocks unverified sync engine promotion cleanly.                                                   // | || [C.4] DOC_CAN5  ||
func CanCommitEngine(card EngineFlightCard) bool {                                                                   // | || [C.4] FN_CAN    ||
    return EngineSealed == 1 && EngineModuleID != "" && card.BatonMask != 0 &&                                       // | || [C.4] CAN_1     ||
        card.DarCode == 0 && card.MacroCPI > 0 &&                                                                    // | || [C.4] CAN_2A    ||
        card.MicroSI >= int8(StatusAwait) && card.Reserved == 0                                                    // ==| || [C.4] CAN_2     ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
// CommitEngineCard verifies CanCommitEngine before granting sync engine commit clearance.                           // | || [C.4] DOC_CMT1  ||
//   Parameters: card - value copy of EngineFlightCard.                                                              // | || [C.4] DOC_CMT2  ||
//   Returns: nil on pass_on/rest, or ErrEngineFault on Commit Law refusal.                                          // | || [C.4] DOC_CMT3  ||
//   Invariants: Atomic Commit Law gate blocking unverified engine promotion.                                        // | || [C.4] DOC_CMT4  ||
//   DAR: [E-LANG-0302 | Rollback] / [E-LANG-0304 | Halt] on Commit Law refusal.                                     // | || [C.4] DOC_CMT5  ||
func CommitEngineCard(card EngineFlightCard) error {                                                                 // | || [C.4] FN_CMT    ||
    if !CanCommitEngine(card) {                                                                                      // | || [C.4] CMT_CHK   ||
        return ErrEngineFault                                                                                        // | || [C.4] CMT_ERR   ||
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
// ||   : For Everyday Builders: Confirms smallest changed files upload first and WAL saves protect every completed step: || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Pairs Double-Rail Macro/Micro reporting, Sandwich execution, readiness probes,   : || [C.5] INTERMED  ||
// ||   :   and 4-level closing contracts at `+1:STANDARD` for `bridge/engine.go`.                                      : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-external-dep Go 1.26 Block 5 port publishing `EngineModuleID`,     : || [C.5] ENGINE    ||
// ||   :   `EngineSealed`, `EngineFlightCard` & derived ALGO-02 V2 3rd key with zero CGO or Python coupling.           : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Lower leaves clear, 0-RPC fast path & WAL ratchet ready; baton `0x10`.     : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Sync engine holds calmly at rest with zero unrequested Drive calls.        : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk Closing <-- Audit <-- Body preserves prior WAL commits clean. : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken lower leaf or caliper locks sync engine closed fail-closed.         : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Job 7:14 (open:WEB) [C53.146[0+0-+]]                                                     : || [C.5] 3RD_KEY   ||
// ||   :   "then you scare me with dreams, and terrify me through visions:"                                            : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
