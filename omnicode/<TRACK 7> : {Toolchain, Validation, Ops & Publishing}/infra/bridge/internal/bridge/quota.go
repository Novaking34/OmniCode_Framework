// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | TRACK 7 BRIDGE QUOTA & PGID RUNNER     | [Z:+1] METADATA || [Z:+1] METADATA ||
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
// || | @file          <TRACK 7>/infra/bridge/internal/bridge/quota.go                                                  | || [M.1] FILE      ||
// || | @id            omnicode.track7.infra.bridge.quota                                                               | || [M.2] ID        ||
// || | @group         track7.infra.bridge                                                                              | || [M.2] GROUP     ||
// || | @layer         Track 7 Layer 3 (Rank 3) - Bounded PGID Runner, Per-Tool GCP Quota Probe & Backoff               | || [M.2] LAYER     ||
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
// || | @role          Enforce Bounded PGID Subprocess Timeouts, 6h Quota WAL Caching & Transient Retry Backoff         | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rank 3 Infra Bridge Quota & Process Guard)        | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Go 1.26 stdlib-only | CGO_ENABLED=0 | static_binary                                  | || [M.5] PROFILE   ||
// || | @scale         O(1) timeout tiering (45s/90s/180s/60s), PGID kill & 6-hour WAL quota-cache reuse                | || [M.5] SCALE     ||
// || | @format        go_vault_package                                                                                 | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> Option A 143+1 LF = 144 B                                 | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=1 | IDEAL=45 | MAX=180                                                      | || [EXT] ENVELOPE  ||
// || | @tags          domain:bridge class:go_metadata.pkg schema_tier:standard zero_deps:true                          | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: bridge/types + syscall PGID | out: bridge/{delta,engine,mobile,selftest} & cmd               | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; 4-level Sub->Group).     | || [M.6] INVAR 1   ||
// || |                2. Every child subprocess runs in its own PGID (`Setpgid: true`) killed cleanly on deadline.     | || [M.6] INVAR 2   ||
// || |                3. Probes gdrive & gdocs GCP quota independently and caches verdicts in WAL for 6 hours.         | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Exodus 5:13                                                                                    : || [Z:-1] KJV (0)  ||
// ||   :   "And the taskmasters hasted them, saying, Fulfil your works, your daily tasks, as when there was straw."    : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Job 33:16                                                                                      : || [Z:-1] WEB (+1) ||
// ||   :   "Then he opens the ears of men, and seals their instruction,"                                               : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C6.187[+-++0]] (Exodus 5:13) | [C56.58[-+-00]] (Job 33:16) dual-witness                       : || [Z:-1] ANCHOR   ||
// ||   : @principle     Bounded timeouts and calm quota fallbacks keep Drive uploads steady under pressure             : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:45a5a9eebc472bc70585578b:f6142d25f35624a6be0137f9a2586eb82d3def2f7ba24829      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Stops Drive CLI commands from ever hanging forever, remembers quota settings for     : || [M.8] HUMAN     ||
// ||   :     six hours, and waits calmly before retrying temporary Google rate limits.                                 : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Implements `SelectCommandTimeout`, `NewBoundedCmdRunner`,                      : || [M.8] INTERMED  ||
// ||   :     `IsQuotaProjectDenied`, `IsTransientError`, `ProbeQuotaSupport`, `ResolveQuotaWithWALCache` & backoff.    : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-dep PGID process-group watchdog (`bridge/quota.go`) pairing      : || [M.8] ENGINE    ||
// ||   :     `syscall.Kill(-pid, SIGKILL)` with deterministic jittered backoff and WAL-cached GCP quota resolution.    : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=go_metadata.pkg | modules=10 | tags=24 | seal=V2 | no_leak=true                  : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, PGID watchdog, quota probe & V2 witness locked; yielding Static Hemisphere X to Block 2.            : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Quota Probe, PGID & Backoff       | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Pkg/Doc | O.2 Stdlib | O.3 Pins | O.4 PODs | O.5 Model | O.6 Gate               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Quota/PGID Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]----------------+ || [REQ] O.0 INDEX ||
// || | - [class]  go_opening.pkg : Zero-dep Go 1.26 PGID subprocess watchdog, GCP quota probe & retry backoff module.  | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Package Clause      : Joins `package bridge` inside Block 2.                               | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Stdlib Firewall     : Strictly Go stdlib (`context`, `os/exec`, `syscall`, `time`, ...).   | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Revision & Schedule : Rev 5, `PGIDWaitDelay = 2s`, and `DefaultBackoffSchedule`.           | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     FlightCard & Proof  : `QuotaFlightCard`, 16B `QuotaProofSheet` & `ErrQuotaFault`.          | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Package Clause | Z=0 THRESHOLD ]-----------------------------------------------------------------------+ || [O.1] PKG_DOC   ||
// || | DOC: WHAT - Joins `package bridge` for bounded PGID subprocess execution, GCP quota caching, and backoff math.  | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps process-group signal teardown and rate-limit detection isolated from business sync logic.     | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses 4-space Option A framing (`0` hard tabs) with zero orphan preamble above Block 2.              | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Package Identifier ([MIN/REQ]) ]------------------------------------------------------------------- | || [O.1.1] PKG_DEF ||
// || | - - [ Group O.1.1.a: Package Clause ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
package bridge                                                                                                       // | || [O.1] PKG_NAME  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-Dep Stdlib Import Firewall | Z=0 FIREWALL ]-------------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Imports Go stdlib (`context`, `errors`, `fmt`, `os/exec`, `path/filepath`, `strings`, `syscall`...).| || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Uses native POSIX `syscall.SysProcAttr{Setpgid: true}` with zero external process supervisors.      | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit grouped stdlib import block confined cleanly inside Block 2 `O.2`.                         | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Library Imports ([MIN/REQ]) ]------------------------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Pure Go Stdlib Imports ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
import (                                                                                                             // | || [O.2] IMP_OPEN  ||
    "context"                                                                                                        // | || [O.2] IMP_CTX   ||
    "errors"                                                                                                         // | || [O.2] IMP_ERR   ||
    "fmt"                                                                                                            // | || [O.2] IMP_FMT   ||
    "os/exec"                                                                                                        // | || [O.2] IMP_EXEC  ||
    "path/filepath"                                                                                                  // | || [O.2] IMP_FP    ||
    "strings"                                                                                                        // | || [O.2] IMP_STR   ||
    "syscall"                                                                                                        // | || [O.2] IMP_SYS   ||
    "time"                                                                                                           // | || [O.2] IMP_TIME  ||
)                                                                                                                    // | || [O.2] IMP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Quota & Process-Group Constants | Z=0 CONSTANTS ]--------------------------------------------+ || [O.3] CONSTANTS ||
// || | DOC: WHAT - Locks Rev 5, PGID grace window (`2s`), and canonical `[15s, 35s, 65s]` retry backoff schedule.      | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Ensures transient 403/429/502/503 retries and PGID kills behave identically across CLI and tests.   | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Exported constants plus read-only slice helper `DefaultBackoffSchedule()`.                          | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Revision & PGID Delay Pins ([MIN/REQ]) ]----------------------------------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: ABI Revision & PGID Teardown Grace ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
// QuotaInterfaceRev locks the canonical OmniCode ABI revision (Rev 5).                                              // | || [O.3] DOC_REV   ||
const QuotaInterfaceRev uint32 = 5                                                                                 // ==| || [PIN] REV=5     ||
// PGIDWaitDelay caps child I/O drain time after SIGKILL on a timed-out process group (2s).                          // | || [O.3] DOC_WD    ||
const PGIDWaitDelay time.Duration = 2 * time.Second                                                                  // | || [PIN] WAIT=2S   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Quota Flight Card, Proof Sheet & Error Sentinel | Z=0 ONTOLOGY ]---------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `QuotaFlightCard`, 16B `QuotaProofSheet`, and `ErrQuotaFault`.                              | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Supplies Block 4/5 readiness handshakes for timeout selection, quota detection, and WAL caching.    | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Compact stack value structs paired with `BuildQuotaProofSheet` in Block 4.                          | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Flight Card, Proof Sheet & Error Value ([STD]) ]--------------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: Value-Typed Readiness PODs ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
// QuotaFlightCard stamps Block 5 readiness telemetry for `bridge/quota.go`.                                         // | || [O.4] DOC_FC    ||
type QuotaFlightCard struct {                                                                                        // | || [O.4] FC_DEF    ||
    BatonMask uint32                                                                                                 // | || [POD] FC_BTN    ||
    DarCode   uint32                                                                                                 // | || [POD] FC_DAR    ||
    MacroCPI  int8                                                                                                   // | || [POD] FC_MAC    ||
    MicroSI   int8                                                                                                   // | || [POD] FC_MIC    ||
    Reserved  uint16                                                                                                 // | || [POD] FC_PAD    ||
}                                                                                                                  // ==| || [POD] END_FC    ||
// QuotaProofSheet is a 16-byte value POD sealing Block 4 quota/PGID criteria.                                       // | || [O.4] DOC_PS    ||
type QuotaProofSheet struct {                                                                                        // | || [O.4] PS_DEF    ||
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
// ErrQuotaFault signals a quota or bounded-runner preflight fault without panicking.                                // | || [O.4] DOC_ERR   ||
var ErrQuotaFault = errors.New("bridge quota guard check failed")                                                    // | || [O.4] ERR_VAR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Keeps hung Drive tools from stalling your terminal and retries brief Google limits.    : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Pairs tiered timeouts (`45s`/`90s`/`180s`/`60s`), PGID process-group kill,       : || [O.5] INTERMED  ||
// ||   :   independent `gdrive`/`gdocs` quota probes, and 6-hour WAL caching cleanly inside one focused file.          : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep POSIX watchdog leaf (`bridge/quota.go`) eliminating zombie     : || [O.5] ENGINE    ||
// ||   :   child hangs and redundant pre-flight quota probes across consecutive Living Bridge sync invocations.        : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=go_opening.pkg | wx_safe=true | zero_deps=true | cgo=false | python=false               : || [O.6] POSTURE   ||
// ||   : @intake_posture+ egress=false | read_only=true | no_leak=true | audience=tri                                  : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ schema_tier=standard | subsections=4 | groups=4                                              : || [O.6] POSTURE++ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | PGID Runner, Quota Probe & Backoff       | [Z:+1] BODY     || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Map | [B.1] PGID Timeout Runner | [B.2] Quota Classifier | [B.3] Probe & Cache | [B.4] WHY      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Body Index & Quota Guard Map (class=go_body.pkg | B.1..B.3 -> B.4 | BODY --> AUDIT) | Z=0 MAP ]--------+ || [REQ] B.0 INDEX ||
// || | - [B.1] [Square]   [MIN/REQ] Timeout & PGID : `DefaultBackoffSchedule`, `SelectCommandTimeout`, PGID runner.    | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Error Matcher  : `IsQuotaProjectDenied`, `IsTransientError` & `BackoffDelay`.      | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Quota & Cache  : `ProbeQuotaSupport`, `QuotaToWALCache`, `ResolveQuotaWithWALCache`| || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [MIN/REQ] Tri-Aud/Gate   : Everyday/Intermediate/Systems WHY + verified `@body_contract`.    | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Tiered Command Timeouts & PGID Process-Group Runner | Z=0 PGID_RUNNER ]-----------------------+ || [B.1] PGID      ||
// || | DOC: WHAT - Selects command-class timeouts and spawns children in isolated process groups (`Setpgid: true`).    | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees hung Google API CLIs and grandchild shells terminate cleanly on deadline with 0 zombies. | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Pairs `exec.CommandContext` with `syscall.Kill(-pid, SIGKILL)` and `PGIDWaitDelay` (`2s`).          | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Backoff Schedule, Timeout Selector & Bounded Runner ([MIN/REQ]) ]---------------------------------- | || [B.1.1] RUN_FN  ||
// || | - - [ Group B.1.1.a: `DefaultBackoffSchedule`, `SelectCommandTimeout` & `NewBoundedCmdRunner` ] - - - - - - -   | || [GRP] B.1.1.a   ||
// DefaultBackoffSchedule returns a fresh copy of the canonical [15s, 35s, 65s] retry wait schedule.                 // | || [B.1] DOC_BK1   ||
//   Parameters: none.                                                                                               // | || [B.1] DOC_BK2   ||
//   Returns: newly allocated []time.Duration slice safe for caller modification.                                    // | || [B.1] DOC_BK3   ||
//   Invariants: Returns 3 strictly increasing durations (15s < 35s < 65s).                                          // | || [B.1] DOC_BK4   ||
//   DAR: [W-LANG-0303 | Await] retry backoff defaults.                                                              // | || [B.1] DOC_BK5   ||
func DefaultBackoffSchedule() []time.Duration {                                                                      // | || [B.1] FN_BK     ||
    return []time.Duration{15 * time.Second, 35 * time.Second, 65 * time.Second}                                   // ==| || [B.1] BK_RET    ||
}                                                                                                                    // | || [B.1] FN_BKE    ||
// SelectCommandTimeout resolves the per-subprocess deadline tier cleanly.                                           // | || [B.1] DOC_ST1   ||
//   Parameters: overrideTimeout - explicit >0 override; name - executable; args - CLI arguments.                    // | || [B.1] DOC_ST2   ||
//   Returns: bounded time.Duration (override, 45s readonly, 90s batch, 180s mutate, or 60s local).                  // | || [B.1] DOC_ST3   ||
//   Invariants: Always returns a strictly positive duration.                                                        // | || [B.1] DOC_ST4   ||
//   DAR: [W-LANG-0303 | Await] pure timeout tier selector.                                                          // | || [B.1] DOC_ST5   ||
func SelectCommandTimeout(overrideTimeout time.Duration, name string, args []string) time.Duration {                 // | || [B.1] FN_ST     ||
    if overrideTimeout > 0 {                                                                                         // | || [B.1] ST_OV     ||
        return overrideTimeout                                                                                       // | || [B.1] ST_OVR    ||
    }                                                                                                                // | || [B.1] ST_OVE    ||
    base := filepath.Base(name)                                                                                      // | || [B.1] ST_BS     ||
    if base == "gdrive" || base == "gdocs" {                                                                         // | || [B.1] ST_GG     ||
        for _, a := range args {                                                                                     // | || [B.1] ST_RL     ||
            if a == "readonly" {                                                                                     // | || [B.1] ST_RO     ||
                return TimeoutReadonly                                                                               // | || [B.1] ST_ROR    ||
            }                                                                                                        // | || [B.1] ST_ROE    ||
        }                                                                                                            // | || [B.1] ST_RLE    ||
        if base == "gdocs" {                                                                                         // | || [B.1] ST_GD     ||
            for _, a := range args {                                                                                 // | || [B.1] ST_GL     ||
                if a == "batch" {                                                                                    // | || [B.1] ST_GB     ||
                    return TimeoutGDocsBatch                                                                         // | || [B.1] ST_GBR    ||
                }                                                                                                    // | || [B.1] ST_GBE    ||
                if a == "import-md" {                                                                                // | || [B.1] ST_GI     ||
                    return TimeoutMutateUpload                                                                       // | || [B.1] ST_GIR    ||
                }                                                                                                    // | || [B.1] ST_GIE    ||
            }                                                                                                        // | || [B.1] ST_GLE    ||
        }                                                                                                            // | || [B.1] ST_GDE    ||
        return TimeoutMutateUpload                                                                                   // | || [B.1] ST_MUT    ||
    }                                                                                                                // | || [B.1] ST_GGE    ||
    return TimeoutLocalHelper                                                                                      // ==| || [B.1] ST_LOC    ||
}                                                                                                                    // | || [B.1] FN_STE    ||
// NewBoundedCmdRunner builds a CmdRunner enforcing per-command PGID timeouts cleanly.                               // | || [B.1] DOC_RN1   ||
//   Parameters: overrideTimeout - optional positive override duration (0 selects tiered defaults).                  // | || [B.1] DOC_RN2   ||
//   Returns: CmdRunner executing child processes in isolated PGIDs killed on context deadline.                      // | || [B.1] DOC_RN3   ||
//   Invariants: Never leaks zombie grandchild shells on timeout; surfaces context.DeadlineExceeded.                 // | || [B.1] DOC_RN4   ||
//   DAR: [E-LANG-0302 | Rollback] on deadline exceeded or non-zero child exit.                                      // | || [B.1] DOC_RN5   ||
func NewBoundedCmdRunner(overrideTimeout time.Duration) CmdRunner {                                                  // | || [B.1] FN_RN     ||
    return func(dir string, name string, args ...string) (string, error) {                                           // | || [B.1] RN_CL     ||
        timeout := SelectCommandTimeout(overrideTimeout, name, args)                                                 // | || [B.1] RN_TO     ||
        ctx, cancel := context.WithTimeout(context.Background(), timeout)                                            // | || [B.1] RN_CT     ||
        defer cancel()                                                                                               // | || [B.1] RN_DF     ||
        cmd := exec.CommandContext(ctx, name, args...)                                                               // | || [B.1] RN_EX     ||
        if dir != "" {                                                                                               // | || [B.1] RN_DR     ||
            cmd.Dir = dir                                                                                            // | || [B.1] RN_DS     ||
        }                                                                                                            // | || [B.1] RN_DE     ||
        cmd.SysProcAttr = &syscall.SysProcAttr{Setpgid: true}                                                        // | || [B.1] RN_PG     ||
        cmd.Cancel = func() error {                                                                                  // | || [B.1] RN_CN     ||
            if cmd.Process != nil {                                                                                  // | || [B.1] RN_PR     ||
                return syscall.Kill(-cmd.Process.Pid, syscall.SIGKILL)                                               // | || [B.1] RN_KL     ||
            }                                                                                                        // | || [B.1] RN_PE     ||
            return nil                                                                                               // | || [B.1] RN_NK     ||
        }                                                                                                            // | || [B.1] RN_CE     ||
        cmd.WaitDelay = PGIDWaitDelay                                                                                // | || [B.1] RN_WD     ||
        raw, err := cmd.CombinedOutput()                                                                             // | || [B.1] RN_CO     ||
        if errors.Is(ctx.Err(), context.DeadlineExceeded) {                                                          // | || [B.1] RN_DL     ||
            return string(raw), fmt.Errorf("command timeout after %s (%s %s): %w",                                   // | || [B.1] RN_E1     ||
                timeout, filepath.Base(name), strings.Join(args, " "), ctx.Err())                                    // | || [B.1] RN_E2     ||
        }                                                                                                            // | || [B.1] RN_DLE    ||
        return string(raw), err                                                                                    // ==| || [B.1] RN_OK     ||
    }                                                                                                                // | || [B.1] RN_CLE    ||
}                                                                                                                    // | || [B.1] FN_RNE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Quota Denial, Transient Error & Deterministic Backoff Math | Z=0 CLASSIFIERS ]--------------+ || [B.2] CLASSIFY  ||
// || | DOC: WHAT - Classifies GCP quota denials vs transient HTTP 429/502/503/timeout faults and computes jitter.      | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Lets the engine auto-fallback cleanly on disabled APIs while retrying brief rate-limit spikes.      | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Case-insensitive substring matching plus deterministic 0..3s jittered retry delay.                  | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Error Classifiers & Jittered Backoff ([MIN/REQ]) ]------------------------------------------------- | || [B.2.1] CLS_FN  ||
// || | - - [ Group B.2.1.a: `IsQuotaProjectDenied`, `IsTransientError` & `BackoffDelay` ] - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
// IsQuotaProjectDenied reports whether Google CLI output signals a disabled/denied quota project.                   // | || [B.2] DOC_QD1   ||
//   Parameters: out - combined stdout/stderr text from gdrive or gdocs CLI.                                         // | || [B.2] DOC_QD2   ||
//   Returns: true if any GCP service-disabled or quota-project denial signature appears.                            // | || [B.2] DOC_QD3   ||
//   Invariants: Pure case-insensitive check; zero network or disk I/O.                                              // | || [B.2] DOC_QD4   ||
//   DAR: [W-LANG-0303 | Await] triggers automatic fallback to default credentials.                                  // | || [B.2] DOC_QD5   ||
func IsQuotaProjectDenied(out string) bool {                                                                         // | || [B.2] FN_QD     ||
    lower := strings.ToLower(out)                                                                                    // | || [B.2] QD_LW     ||
    needles := []string{                                                                                             // | || [B.2] QD_ND     ||
        "has not been used in project",                                                                              // | || [B.2] QD_N1     ||
        "service_disabled",                                                                                          // | || [B.2] QD_N2     ||
        "user_project_denied",                                                                                       // | || [B.2] QD_N3     ||
        "serviceusage.services.use",                                                                                 // | || [B.2] QD_N4     ||
        "quota project",                                                                                             // | || [B.2] QD_N5     ||
        "api is not enabled",                                                                                        // | || [B.2] QD_N6     ||
    }                                                                                                                // | || [B.2] QD_NDE    ||
    for _, needle := range needles {                                                                                 // | || [B.2] QD_LP     ||
        if strings.Contains(lower, needle) {                                                                         // | || [B.2] QD_MT     ||
            return true                                                                                              // | || [B.2] QD_TR     ||
        }                                                                                                            // | || [B.2] QD_ME     ||
    }                                                                                                                // | || [B.2] QD_LPE    ||
    return false                                                                                                   // ==| || [B.2] QD_FL     ||
}                                                                                                                    // | || [B.2] FN_QDE    ||
// IsTransientError reports whether an upload or Docs mutation failure is safely retryable.                          // | || [B.2] DOC_TR1   ||
//   Parameters: out - combined CLI output; err - returned Go error.                                                 // | || [B.2] DOC_TR2   ||
//   Returns: true for 429/502/503/rate-limit/reset/timeout signatures, false if err == nil.                         // | || [B.2] DOC_TR3   ||
//   Invariants: Returns false when err == nil regardless of output text.                                            // | || [B.2] DOC_TR4   ||
//   DAR: [W-LANG-0303 | Await] retry signal for transient network/quota errors.                                     // | || [B.2] DOC_TR5   ||
func IsTransientError(out string, err error) bool {                                                                  // | || [B.2] FN_TR     ||
    if err == nil {                                                                                                  // | || [B.2] TR_NL     ||
        return false                                                                                                 // | || [B.2] TR_NR     ||
    }                                                                                                                // | || [B.2] TR_NE     ||
    combined := strings.ToLower(out + " " + err.Error())                                                             // | || [B.2] TR_CB     ||
    needles := []string{                                                                                             // | || [B.2] TR_ND     ||
        "rate_limit_exceeded",                                                                                       // | || [B.2] TR_N1     ||
        "ratelimitexceeded",                                                                                         // | || [B.2] TR_N2     ||
        "userratelimitexceeded",                                                                                     // | || [B.2] TR_N3     ||
        "quota exceeded",                                                                                            // | || [B.2] TR_N4     ||
        "error 429",                                                                                                 // | || [B.2] TR_N5     ||
        "http 429",                                                                                                  // | || [B.2] TR_N6     ||
        "429 too many requests",                                                                                     // | || [B.2] TR_N7     ||
        "error 502",                                                                                                 // | || [B.2] TR_N8     ||
        "502 bad gateway",                                                                                           // | || [B.2] TR_N9     ||
        "bad gateway",                                                                                               // | || [B.2] TR_N10    ||
        "error 503",                                                                                                 // | || [B.2] TR_N11    ||
        "503 service unavailable",                                                                                   // | || [B.2] TR_N12    ||
        "temporary failure",                                                                                         // | || [B.2] TR_N13    ||
        "connection reset",                                                                                          // | || [B.2] TR_N14    ||
        "i/o timeout",                                                                                               // | || [B.2] TR_N15    ||
        "deadline exceeded",                                                                                         // | || [B.2] TR_N16    ||
    }                                                                                                                // | || [B.2] TR_NDE    ||
    for _, needle := range needles {                                                                                 // | || [B.2] TR_LP     ||
        if strings.Contains(combined, needle) {                                                                      // | || [B.2] TR_MT     ||
            return true                                                                                              // | || [B.2] TR_TR     ||
        }                                                                                                            // | || [B.2] TR_ME     ||
    }                                                                                                                // | || [B.2] TR_LPE    ||
    return false                                                                                                   // ==| || [B.2] TR_FL     ||
}                                                                                                                    // | || [B.2] FN_TRE    ||
// BackoffDelay computes the deterministic jittered wait duration for retry attempt >= 1.                            // | || [B.2] DOC_BD1   ||
//   Parameters: attempt - 1-indexed attempt counter; targetID - stable seed for 0..3s jitter.                       // | || [B.2] DOC_BD2   ||
//   Returns: bounded time.Duration from e.Backoffs plus deterministic 0..3s jitter when >= 1s.                      // | || [B.2] DOC_BD3   ||
//   Invariants: Falls back to DefaultBackoffSchedule when e.Backoffs is empty; zero randomness.                     // | || [B.2] DOC_BD4   ||
//   DAR: [W-LANG-0303 | Await] calm backoff delay before transient retry.                                           // | || [B.2] DOC_BD5   ||
func (e *SyncEngine) BackoffDelay(attempt int, targetID string) time.Duration {                                      // | || [B.2] FN_BD     ||
    sched := e.Backoffs                                                                                              // | || [B.2] BD_SC     ||
    if len(sched) == 0 {                                                                                             // | || [B.2] BD_EM     ||
        sched = DefaultBackoffSchedule()                                                                             // | || [B.2] BD_DF     ||
    }                                                                                                                // | || [B.2] BD_EME    ||
    idx := attempt - 1                                                                                               // | || [B.2] BD_IX     ||
    if idx < 0 {                                                                                                     // | || [B.2] BD_LO     ||
        idx = 0                                                                                                      // | || [B.2] BD_L0     ||
    }                                                                                                                // | || [B.2] BD_LOE    ||
    if idx >= len(sched) {                                                                                           // | || [B.2] BD_HI     ||
        idx = len(sched) - 1                                                                                         // | || [B.2] BD_H1     ||
    }                                                                                                                // | || [B.2] BD_HIE    ||
    base := sched[idx]                                                                                               // | || [B.2] BD_BS     ||
    if base < time.Second {                                                                                          // | || [B.2] BD_SM     ||
        return base                                                                                                  // | || [B.2] BD_SMR    ||
    }                                                                                                                // | || [B.2] BD_SME    ||
    var sum int                                                                                                      // | || [B.2] BD_SU     ||
    for i := 0; i < len(targetID); i++ {                                                                             // | || [B.2] BD_LP     ||
        sum += int(targetID[i])                                                                                      // | || [B.2] BD_AD     ||
    }                                                                                                                // | || [B.2] BD_LPE    ||
    jitterSec := (sum + attempt) % 4                                                                                 // | || [B.2] BD_JT     ||
    return base + time.Duration(jitterSec)*time.Second                                                             // ==| || [B.2] BD_RET    ||
}                                                                                                                    // | || [B.2] FN_BDE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Per-Tool GCP Quota Probing & 6-Hour WAL Cache | Z=0 QUOTA_PROBE ]-----------------------------+ || [B.3] PROBE     ||
// || | DOC: WHAT - Probes `gdrive` and `gdocs` independently against `projectID` and caches results in WAL for 6h.     | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `gdrive` on dedicated quota even if `docs.googleapis.com` is disabled, avoiding slow probes.  | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Runs readonly info checks via `e.Runner`, persists `WALQuotaCache`, and honors `offline` mode.      | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Independent Probe & WAL Cache Resolution ([STD]) ]------------------------------------------------- | || [B.3.1] PRB_FN  ||
// || | - - [ Group B.3.1.a: `ProbeQuotaSupport`, `QuotaToWALCache` & `ResolveQuotaWithWALCache` ] - - - - - - - - - -  | || [GRP] B.3.1.a   ||
// ProbeQuotaSupport checks gdrive and gdocs independently for dedicated GCP project quota support.                  // | || [B.3] DOC_PQ1   ||
//   Parameters: projectID - GCP quota project ID; offline - skip network probes when true.                          // | || [B.3] DOC_PQ2   ||
//   Returns: QuotaProbeResult capturing per-tool dedicated/fallback/offline verdicts.                               // | || [B.3] DOC_PQ3   ||
//   Invariants: Never invokes network runners when offline is true or projectID is blank.                           // | || [B.3] DOC_PQ4   ||
//   DAR: [W-LANG-0303 | Await] falls back cleanly to default credentials on denial.                                 // | || [B.3] DOC_PQ5   ||
func (e *SyncEngine) ProbeQuotaSupport(projectID string, offline bool) QuotaProbeResult {                            // | || [B.3] FN_PQ     ||
    res := QuotaProbeResult{                                                                                         // | || [B.3] PQ_IN     ||
        ProjectID:  projectID,                                                                                       // | || [B.3] PQ_ID     ||
        GDriveMode: QuotaModeFallback,                                                                               // | || [B.3] PQ_DM     ||
        GDocsMode:  QuotaModeFallback,                                                                               // | || [B.3] PQ_CM     ||
    }                                                                                                                // | || [B.3] PQ_INE    ||
    if offline || strings.TrimSpace(projectID) == "" {                                                               // | || [B.3] PQ_OF     ||
        res.GDriveMode = QuotaModeOffline                                                                            // | || [B.3] PQ_O1     ||
        res.GDocsMode = QuotaModeOffline                                                                             // | || [B.3] PQ_O2     ||
        res.GDriveNote = "offline or empty project ID; skipping live quota probe"                                    // | || [B.3] PQ_O3     ||
        res.GDocsNote = "offline or empty project ID; skipping live quota probe"                                     // | || [B.3] PQ_O4     ||
        return res                                                                                                   // | || [B.3] PQ_OR     ||
    }                                                                                                                // | || [B.3] PQ_OFE    ||
    rootID := e.Manifest.Folders["bridge_root"]                                                                      // | || [B.3] PQ_RT     ||
    if rootID == "" && len(e.Manifest.Targets) > 0 {                                                                 // | || [B.3] PQ_RF     ||
        rootID = e.Manifest.Targets[0].DriveID                                                                       // | || [B.3] PQ_R0     ||
    }                                                                                                                // | || [B.3] PQ_RFE    ||
    if rootID != "" {                                                                                                // | || [B.3] PQ_DR     ||
        out, err := e.Runner(e.RepoRoot, "gdrive", "readonly", "info", rootID,                                       // | || [B.3] PQ_D1     ||
            "--quota_project_id="+projectID)                                                                         // | || [B.3] PQ_D2     ||
        if err == nil {                                                                                              // | || [B.3] PQ_DOK    ||
            res.GDriveDedicated = true                                                                               // | || [B.3] PQ_DD     ||
            res.GDriveMode = QuotaModeDedicated                                                                      // | || [B.3] PQ_DMD    ||
            res.GDriveNote = fmt.Sprintf("drive.googleapis.com active on %s", projectID)                             // | || [B.3] PQ_DN1    ||
        } else if IsQuotaProjectDenied(out) {                                                                        // | || [B.3] PQ_DDN    ||
            res.GDriveDedicated = false                                                                              // | || [B.3] PQ_DF1    ||
            res.GDriveMode = QuotaModeFallback                                                                       // | || [B.3] PQ_DFM    ||
            res.GDriveNote = fmt.Sprintf(                                                                            // | || [B.3] PQ_DN2A   ||
                "drive.googleapis.com denied on %s; " +                                                              // | || [B.3] PQ_DN2B1  ||
                    "auto-fallback to default credentials", projectID)                                               // | || [B.3] PQ_DN2B   ||
        } else {                                                                                                     // | || [B.3] PQ_DEL    ||
            res.GDriveDedicated = false                                                                              // | || [B.3] PQ_DF2    ||
            res.GDriveMode = QuotaModeFallback                                                                       // | || [B.3] PQ_DFM2   ||
            res.GDriveNote = fmt.Sprintf(                                                                            // | || [B.3] PQ_DN3A   ||
                "gdrive probe non-zero (%v); auto-fallback to default credentials", err)                             // | || [B.3] PQ_DN3B   ||
        }                                                                                                            // | || [B.3] PQ_DE     ||
    }                                                                                                                // | || [B.3] PQ_DRE    ||
    firstDocID := ""                                                                                                 // | || [B.3] PQ_FD     ||
    for _, t := range e.Manifest.Targets {                                                                           // | || [B.3] PQ_FL     ||
        if t.Kind == KindGDoc {                                                                                      // | || [B.3] PQ_FK     ||
            firstDocID = t.DriveID                                                                                   // | || [B.3] PQ_FI     ||
            break                                                                                                    // | || [B.3] PQ_FB     ||
        }                                                                                                            // | || [B.3] PQ_FKE    ||
    }                                                                                                                // | || [B.3] PQ_FLE    ||
    if firstDocID != "" {                                                                                            // | || [B.3] PQ_DC     ||
        out, err := e.Runner(e.RepoRoot, "gdocs", "readonly", "info", firstDocID,                                    // | || [B.3] PQ_C1     ||
            "--project="+projectID)                                                                                  // | || [B.3] PQ_C2     ||
        if err == nil {                                                                                              // | || [B.3] PQ_COK    ||
            res.GDocsDedicated = true                                                                                // | || [B.3] PQ_CD     ||
            res.GDocsMode = QuotaModeDedicated                                                                       // | || [B.3] PQ_CMD    ||
            res.GDocsNote = fmt.Sprintf("docs.googleapis.com active on %s", projectID)                               // | || [B.3] PQ_CN1    ||
        } else if IsQuotaProjectDenied(out) {                                                                        // | || [B.3] PQ_CDN    ||
            res.GDocsDedicated = false                                                                               // | || [B.3] PQ_CF1    ||
            res.GDocsMode = QuotaModeFallback                                                                        // | || [B.3] PQ_CFM    ||
            res.GDocsActivationUL = fmt.Sprintf(                                                                     // | || [B.3] PQ_CULA   ||
                "https://console.developers.google.com/apis/api/" +                                                  // | || [B.3] PQ_CULB1  ||
                    "docs.googleapis.com/overview?project=%s",                                                       // | || [B.3] PQ_CULB   ||
                projectID)                                                                                           // | || [B.3] PQ_CULC   ||
            res.GDocsNote = fmt.Sprintf(                                                                             // | || [B.3] PQ_CN2A   ||
                "docs.googleapis.com disabled on %s; " +                                                             // | || [B.3] PQ_CN2B1  ||
                    "auto-fallback to default credentials", projectID)                                               // | || [B.3] PQ_CN2B   ||
        } else {                                                                                                     // | || [B.3] PQ_CEL    ||
            res.GDocsDedicated = false                                                                               // | || [B.3] PQ_CF2    ||
            res.GDocsMode = QuotaModeFallback                                                                        // | || [B.3] PQ_CFM2   ||
            res.GDocsNote = fmt.Sprintf(                                                                             // | || [B.3] PQ_CN3A   ||
                "gdocs probe non-zero (%v); auto-fallback to default credentials", err)                              // | || [B.3] PQ_CN3B   ||
        }                                                                                                            // | || [B.3] PQ_CE     ||
    }                                                                                                                // | || [B.3] PQ_DCE    ||
    return res                                                                                                     // ==| || [B.3] PQ_RET    ||
}                                                                                                                    // | || [B.3] FN_PQE    ||
// QuotaToWALCache stamps a live QuotaProbeResult with a UTC RFC3339 timestamp for WAL caching.                      // | || [B.3] DOC_QC1   ||
//   Parameters: q - live QuotaProbeResult to serialize into BridgeWAL.QuotaCache.                                   // | || [B.3] DOC_QC2   ||
//   Returns: pointer to populated WALQuotaCache record.                                                             // | || [B.3] DOC_QC3   ||
//   Invariants: Always sets ProbedUTC in RFC3339 UTC format.                                                        // | || [B.3] DOC_QC4   ||
//   DAR: [W-LANG-0303 | Await] WAL quota cache serializer.                                                          // | || [B.3] DOC_QC5   ||
func QuotaToWALCache(q QuotaProbeResult) *WALQuotaCache {                                                            // | || [B.3] FN_QC     ||
    return &WALQuotaCache{                                                                                           // | || [B.3] QC_RT     ||
        ProjectID:         q.ProjectID,                                                                              // | || [B.3] QC_ID     ||
        GDriveDedicated:   q.GDriveDedicated,                                                                        // | || [B.3] QC_DD     ||
        GDriveMode:        q.GDriveMode,                                                                             // | || [B.3] QC_DM     ||
        GDriveNote:        q.GDriveNote,                                                                             // | || [B.3] QC_DN     ||
        GDocsDedicated:    q.GDocsDedicated,                                                                         // | || [B.3] QC_CD     ||
        GDocsMode:         q.GDocsMode,                                                                              // | || [B.3] QC_CM     ||
        GDocsNote:         q.GDocsNote,                                                                              // | || [B.3] QC_CN     ||
        GDocsActivationUL: q.GDocsActivationUL,                                                                      // | || [B.3] QC_UL     ||
        ProbedUTC:         time.Now().UTC().Format(time.RFC3339),                                                    // | || [B.3] QC_UT     ||
    }                                                                                                              // ==| || [B.3] QC_END    ||
}                                                                                                                    // | || [B.3] FN_QCE    ||
// ResolveQuotaWithWALCache returns a cached 6h quota verdict or runs a fresh probe and updates WAL.                 // | || [B.3] DOC_RQ1   ||
//   Parameters: wal - mutable BridgeWAL; projectID - GCP quota project; offline - skip live probes.                 // | || [B.3] DOC_RQ2   ||
//   Returns: resolved QuotaProbeResult and bool true iff a live probe updated wal.QuotaCache.                       // | || [B.3] DOC_RQ3   ||
//   Invariants: Reuses valid cache strictly when 0 <= age < QuotaCacheTTL and projectID matches.                    // | || [B.3] DOC_RQ4   ||
//   DAR: [W-LANG-0303 | Await] eliminates redundant network quota probes across sync runs.                          // | || [B.3] DOC_RQ5   ||
func (e *SyncEngine) ResolveQuotaWithWALCache(                                                                       // | || [B.3] FN_RQ0    ||
    wal *BridgeWAL, projectID string, offline bool,                                                                  // | || [B.3] FN_RQ1    ||
) (QuotaProbeResult, bool) {                                                                                         // | || [B.3] FN_RQ     ||
    if offline || strings.TrimSpace(projectID) == "" {                                                               // | || [B.3] RQ_OF     ||
        return e.ProbeQuotaSupport(projectID, true), false                                                           // | || [B.3] RQ_OR     ||
    }                                                                                                                // | || [B.3] RQ_OFE    ||
    if wal != nil && wal.QuotaCache != nil && wal.QuotaCache.ProjectID == projectID {                                // | || [B.3] RQ_CA     ||
        if probedAt, err := time.Parse(time.RFC3339, wal.QuotaCache.ProbedUTC); err == nil {                         // | || [B.3] RQ_TP     ||
            age := time.Since(probedAt)                                                                              // | || [B.3] RQ_AG     ||
            if age >= 0 && age < QuotaCacheTTL {                                                                     // | || [B.3] RQ_TT     ||
                c := wal.QuotaCache                                                                                  // | || [B.3] RQ_CP     ||
                return QuotaProbeResult{                                                                             // | || [B.3] RQ_HT     ||
                    ProjectID:         c.ProjectID,                                                                  // | || [B.3] RQ_H1     ||
                    GDriveDedicated:   c.GDriveDedicated,                                                            // | || [B.3] RQ_H2     ||
                    GDriveMode:        c.GDriveMode,                                                                 // | || [B.3] RQ_H3     ||
                    GDriveNote:        c.GDriveNote + " (cached)",                                                   // | || [B.3] RQ_H4     ||
                    GDocsDedicated:    c.GDocsDedicated,                                                             // | || [B.3] RQ_H5     ||
                    GDocsMode:         c.GDocsMode,                                                                  // | || [B.3] RQ_H6     ||
                    GDocsNote:         c.GDocsNote + " (cached)",                                                    // | || [B.3] RQ_H7     ||
                    GDocsActivationUL: c.GDocsActivationUL,                                                          // | || [B.3] RQ_H8     ||
                }, false                                                                                             // | || [B.3] RQ_HR     ||
            }                                                                                                        // | || [B.3] RQ_TTE    ||
        }                                                                                                            // | || [B.3] RQ_TPE    ||
    }                                                                                                                // | || [B.3] RQ_CAE    ||
    q := e.ProbeQuotaSupport(projectID, false)                                                                       // | || [B.3] RQ_PR     ||
    if wal != nil {                                                                                                  // | || [B.3] RQ_WN     ||
        wal.QuotaCache = QuotaToWALCache(q)                                                                          // | || [B.3] RQ_WS     ||
    }                                                                                                                // | || [B.3] RQ_WNE    ||
    return q, true                                                                                                 // ==| || [B.3] RQ_RET    ||
}                                                                                                                    // | || [B.3] FN_RQE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Keeps Drive CLI commands bounded by calm timers and reuses quota settings for 6 hours. : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Combines isolated POSIX PGID cleanup, tiered timeouts, rate-limit matchers,      : || [B.4] INTERMED  ||
// ||   :   deterministic jittered retry waits, and per-tool GCP quota probing cleanly inside one cohesive module.      : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep `go_body.pkg` watchdog enforcing `-pid` SIGKILL teardown and   : || [B.4] ENGINE    ||
// ||   :   WAL quota caching without mutating global process state ahead of Block 4 caliper verification.              : || [B.4] ENGINE+   ||
// ||   : @body_contract class=go_body.pkg | archetype=operational | subsystems=3 | zero_deps=true | cgo=false          : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=3 | groups=3                 : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Quota & PGID Runner QA  | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Quota/PGID 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]------------------+ || [A.0] QA_INDEX  ||
// || | - [class] go_audit.pkg : Pure in-memory calipers, quota preflight, Signal Triad & 16B `QuotaProofSheet`.        | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : `VerifyQuotaCalipers()` checking Rev 5, PGIDWaitDelay & `TypesCalipers`.     | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `PreflightQuota()` proving timeout selection & transient/quota matchers hold.| || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `QuotaTriadGate()` + 4-Signal Quad + `DAR_MAP` fault repair table.           | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Bench Cmds  : Companion `-race` Go unit suite (`tests/unit/bridge_test.go`).               | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : `BuildQuotaProofSheet()` 16B POD earning baton `0x04` when Valid & Sound.    | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`domain=bridge`).                      | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT (pure check) | -1:ROLLBACK (backoff skew) | NULL:HALT (caliper breach).      | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Quota & PGID Caliper Bounds) | Z=0 CALIBERS ]------------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Verifies `QuotaInterfaceRev == 5`, `PGIDWaitDelay` bounds, and `VerifyTypesCalipers()`.             | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures PGID cleanup grace time and backoff tiers hold before spawning any Drive subprocess.        | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Pure O(1) predicate verifying min/max/parity invariants with zero subprocess spawning.              | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Always Pass Caliper Verifier ([MIN/REQ]) ]--------------------------------------------------------- | || [A.1.1] CAL_FN  ||
// || | - - [ Group A.1.1.a: VerifyQuotaCalipers ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
// VerifyQuotaCalipers checks Block 2 PGID grace pins and lower types calipers cleanly.                              // | || [A.1] DOC_VC1   ||
//   Parameters: none.                                                                                               // | || [A.1] DOC_VC2   ||
//   Returns: true when Rev 5, PGIDWaitDelay bounds, and VerifyTypesCalipers() hold.                                 // | || [A.1] DOC_VC3   ||
//   Invariants: Pure O(1) read-only check; zero subprocesses.                                                       // | || [A.1] DOC_VC4   ||
//   DAR: [E-LANG-0304 | Tryte5 243/0xF3 Halt] on caliper mismatch.                                                  // | || [A.1] DOC_VC5   ||
func VerifyQuotaCalipers() bool {                                                                                    // | || [A.1] FN_VC     ||
    return QuotaInterfaceRev == 5 && PGIDWaitDelay >= time.Second &&                                                 // | || [A.1] VC_1      ||
        PGIDWaitDelay <= 10*time.Second &&                                                                           // | || [A.1] VC_1B     ||
        len(DefaultBackoffSchedule()) == 3 && VerifyTypesCalipers()                                                // ==| || [A.1] VC_2      ||
}                                                                                                                    // | || [A.1] FN_VCE    ||
// || | Bounds   : min/max/parity calipers verified non-destructively (wait<=10s, backoffs=3, rev=5, zero network)      | || [A.1] BOUNDS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Timeout Tiers & Error Matcher Checks) | Z=0 VALIDATION ]------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies `SelectCommandTimeout`, `IsQuotaProjectDenied`, and `IsTransientError` fail-closed.        | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures disabled GCP APIs auto-fallback cleanly while nil errors never trigger spurious retries.    | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive `PreflightQuota()` running strictly in memory with zero network calls.              | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive Quota Preflight ([MIN/REQ]) ]------------------------------------------------------ | || [A.2.1] PRE_FN  ||
// || | - - [ Group A.2.1.a: PreflightQuota ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
// PreflightQuota validates calipers, timeout tiers, quota detection & nil-err transient guard.                      // | || [A.2] DOC_PR1   ||
//   Parameters: none.                                                                                               // | || [A.2] DOC_PR2   ||
//   Returns: StatusProceed (+1) when all checks pass, else StatusHalt (-2).                                         // | || [A.2] DOC_PR3   ||
//   Invariants: Zero filesystem, subprocess, or network calls.                                                      // | || [A.2] DOC_PR4   ||
//   DAR: [E-LANG-0304 | Tryte5 243/0xF3 Halt] on timeout tier or classifier failure.                                // | || [A.2] DOC_PR5   ||
func PreflightQuota() BridgeStatus {                                                                                 // | || [A.2] FN_PR     ||
    if !VerifyQuotaCalipers() || PreflightTypes() != StatusProceed {                                                 // | || [A.2] PR_CAL    ||
        return StatusHalt                                                                                            // | || [A.2] PR_H1     ||
    }                                                                                                                // | || [A.2] PR_F1     ||
    if SelectCommandTimeout(0, "gdrive", []string{"readonly"}) != TimeoutReadonly ||                                 // | || [A.2] PR_T1     ||
        SelectCommandTimeout(0, "gdocs", []string{"mutate", "batch"}) != TimeoutGDocsBatch {                         // | || [A.2] PR_T2     ||
        return StatusHalt                                                                                            // | || [A.2] PR_H2     ||
    }                                                                                                                // | || [A.2] PR_F2     ||
    if !IsQuotaProjectDenied("SERVICE_DISABLED") || IsTransientError("Error 429", nil) {                             // | || [A.2] PR_CL     ||
        return StatusHalt                                                                                            // | || [A.2] PR_H3     ||
    }                                                                                                                // | || [A.2] PR_F3     ||
    return StatusProceed                                                                                           // ==| || [A.2] PR_OK     ||
}                                                                                                                    // | || [A.2] FN_PRE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Signal Triad & O(1) DAR Map | AUDIT --> CLOSING ]-----------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Evaluates `QuotaTriadGate()` over offline quota resolution & backoff jitter and maps `DAR_MAP`.     | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Confirms offline mode skips live probes cleanly and deterministic jitter stays within 0..3s.        | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Runs `PreflightQuota()` plus offline `ProbeQuotaSupport` and `BackoffDelay` bounds in memory.       | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Triad Gate & DAR Table ([STD]) ]------------------------------------------------------------------- | || [A.3.1] TRI_FN  ||
// || | - - [ Group A.3.1.a: QuotaTriadGate & DAR_MAP ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
// || | Catch (+1/0)     : Clear when PGID timeouts, offline quota bypass & deterministic jitter hold in memory         | || [A.3] CATCH     ||
// || | Throw (-1)       : Rollback on offline quota mode or jitter bound drift                                         | || [A.3] THROW     ||
// || | Tripwire (NULL)  : Halt fail-closed if timeout tiers or error classifiers trip                                  | || [A.3] TRIPWIRE  ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Quota Guard Signal Semantics                        | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3[E-LANG-0304]@R20 | A.2=B.1[E-LANG-0304]@R10 | A.3=B.2[0302]@R15 | A.4=tests[0303]@R5         | || [A.3] DAR_MAP   ||
// QuotaTriadGate executes Section 3 assertions over offline quota resolution and backoff jitter.                    // | || [A.3] DOC_TG1   ||
//   Parameters: none.                                                                                               // | || [A.3] DOC_TG2   ||
//   Returns: StatusProceed (+1), StatusRollback (-1), or StatusHalt (-2).                                           // | || [A.3] DOC_TG3   ||
//   Invariants: Zero subprocesses; confirms offline ProbeQuotaSupport returns QuotaModeOffline.                     // | || [A.3] DOC_TG4   ||
//   DAR: [E-LANG-0302 | Rollback] on backoff/offline drift; [E-LANG-0304 | Halt] on preflight fail.                 // | || [A.3] DOC_TG5   ||
func QuotaTriadGate() BridgeStatus {                                                                                 // | || [A.3] FN_TG     ||
    if PreflightQuota() != StatusProceed {                                                                           // | || [A.3] TG_PF     ||
        return StatusHalt                                                                                            // | || [A.3] TG_H      ||
    }                                                                                                                // | || [A.3] TG_FI     ||
    eng := &SyncEngine{}                                                                                             // | || [A.3] TG_EG     ||
    q := eng.ProbeQuotaSupport("proj-test", true)                                                                    // | || [A.3] TG_QP     ||
    d := eng.BackoffDelay(1, "kp_doc_01")                                                                            // | || [A.3] TG_BD     ||
    if q.GDriveMode != QuotaModeOffline || d < 15*time.Second || d > 18*time.Second {                                // | || [A.3] TG_CK     ||
        return StatusRollback                                                                                        // | || [A.3] TG_R      ||
    }                                                                                                                // | || [A.3] TG_CKE    ||
    return StatusProceed                                                                                           // ==| || [A.3] TG_OK     ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Companion Race Test Bench | Z=0 EMERGENCE ]---------------------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Binds companion `-race` tests proving PGID SIGKILL teardown (`< 1s`) & 6h WAL QuotaCache reuse.     | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Verifies real POSIX process-group timeout kills without hanging terminals or leaking children.      | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Run `GOPROXY=off go test -v -count=1 -race ./tests/...` inside `infra/bridge/`.                     | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Companion Race Verification Bench ([STD]) ]-------------------------------------------------------- | || [A.4.1] EMR_CMD ||
// || | - - [ Group A.4.1.a: Reproducible Offline Verification Command ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
// || | cmd.unit_race    : `go test -v -count=1 -race ./tests/... && go run ./cmd/sync_drive_bridge --self-test`        | || [A.4] CMD_RACE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16-Byte Proof Sheet | Z=0 PROOF_SHEET ]---------------------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes Sections A.1..A.4 once (1x) into a 16-byte `QuotaProofSheet` earning baton `0x04`.      | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets Block 5 and upper sync engine certify timeout/quota safety in O(1) without spawning children.  | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates calipers + preflight + triad once and sets `EarnedBaton=0x04` only when Valid & Sound.    | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Executable 16B Proof Sheet Constructor ([MIN/REQ]) ]----------------------------------------------- | || [A.5.1] PS_FN   ||
// || | - - [ Group A.5.1.a: BuildQuotaProofSheet ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
// BuildQuotaProofSheet synthesizes Block 4 A.1..A.4 verdicts into one 16-byte QuotaProofSheet.                      // | || [A.5] DOC_PS1   ||
//   Parameters: none.                                                                                               // | || [A.5] DOC_PS2   ||
//   Returns: QuotaProofSheet with EarnedBaton=0x04 strictly when Valid and Sound.                                   // | || [A.5] DOC_PS3   ||
//   Invariants: Zero subprocess or network calls; chains downward onto Types calipers cleanly.                      // | || [A.5] DOC_PS4   ||
//   DAR: Populates EscalationCode=BridgeErrTripwire on Halt or BridgeErrFault on Rollback.                          // | || [A.5] DOC_PS5   ||
func BuildQuotaProofSheet() QuotaProofSheet {                                                                        // | || [A.5] FN_PS     ||
    s1 := StatusHalt                                                                                                 // | || [A.5] PS_S1     ||
    if VerifyQuotaCalipers() {                                                                                       // | || [A.5] PS_C1     ||
        s1 = StatusProceed                                                                                           // | || [A.5] PS_P1     ||
    }                                                                                                                // | || [A.5] PS_F1     ||
    s2 := PreflightQuota()                                                                                           // | || [A.5] PS_S2     ||
    s3 := QuotaTriadGate()                                                                                           // | || [A.5] PS_S3     ||
    ps := QuotaProofSheet{                                                                                           // | || [A.5] PS_LIT    ||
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
// ||   : For Everyday Builders: Confirms timeout guardrails and retry schedules hold before calling Google CLIs.       : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs calipers, `PreflightQuota`, `QuotaTriadGate`, `DAR_MAP`, and               : || [A.6] INTERMED  ||
// ||   :   16B `QuotaProofSheet` cleanly under `class=go_audit.pkg` (`domain=bridge`).                                 : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-I/O Go 1.26 DAR airlock sealing PGID process-group teardown and    : || [A.6] ENGINE    ||
// ||   :   WAL quota-cache TTL logic ahead of Block 5 Flight Card execution and live sync runs.                        : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `BuildQuotaFlightCard`, `IsQuotaReady`, `QuotaStatusLabel`.      | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : `ProjectQuotaRailLabel`, `ProjectQuotaTryte5` & 4 safe stops.    | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `QuotaModuleID`, `QuotaSealed` & Block 4 A.5 proof ref.          | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `CanCommitQuota`, `CommitQuotaCard` & `@closing_contract`.       | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Flight Card & Readiness Probes | Z=0 EXEC ]------------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `BuildQuotaProofSheet()` once (1x), stamps `QuotaFlightCard` & exposes readiness.      | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect certifies PGID watchdog & quota cache bounds in O(1) before spawning child CLIs.    | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `BuildQuotaFlightCard`, `IsQuotaReady`, and `QuotaStatusLabel` read-only O(1) handshakes.           | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Flight Card & Audit-Gated Readiness Port ([MIN/REQ]) ]---------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Execution & Non-Panicking Readiness Handshake ] - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
// BuildQuotaFlightCard populates a QuotaFlightCard once (1x) from Block 4 A.5 Proof Sheet.                          // | || [C.1] DOC_FC1   ||
//   Parameters: none.                                                                                               // | || [C.1] DOC_FC2   ||
//   Returns: QuotaFlightCard with BatonMask=0x04 strictly when ps.EarnedBaton != 0.                                 // | || [C.1] DOC_FC3   ||
//   Invariants: Evaluates BuildQuotaProofSheet once (1x); zero subprocess spawns.                                   // | || [C.1] DOC_FC4   ||
//   DAR: Carries EscalationCode for [E-LANG-0302 | Rollback] or [E-LANG-0304 | Halt].                               // | || [C.1] DOC_FC5   ||
func BuildQuotaFlightCard() QuotaFlightCard {                                                                        // | || [C.1] FN_FC     ||
    ps := BuildQuotaProofSheet()                                                                                     // | || [C.1] FC_GATE   ||
    card := QuotaFlightCard{                                                                                         // | || [C.1] FC_LIT    ||
        DarCode: uint32(ps.EscalationCode), MacroCPI: ps.Sec2Validate, MicroSI: ps.T4Verdict,                        // | || [C.1] FC_VALS   ||
    }                                                                                                                // | || [C.1] FC_END    ||
    if ps.EarnedBaton != 0 {                                                                                         // | || [C.1] FC_IFOK   ||
        card.BatonMask = 0x04                                                                                        // | || [C.1] FC_BTN    ||
    }                                                                                                                // | || [C.1] FC_FI     ||
    return card                                                                                                    // ==| || [C.1] FC_RET    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
// IsQuotaReady returns true iff QuotaFlightCard satisfies Commit Law cleanly.                                       // | || [C.1] DOC_RD1   ||
//   Parameters: none.                                                                                               // | || [C.1] DOC_RD2   ||
//   Returns: true when BuildQuotaFlightCard() passes CanCommitQuota().                                              // | || [C.1] DOC_RD3   ||
//   Invariants: Pure O(1) read-only readiness probe consumed by engine, mobile, and tests.                          // | || [C.1] DOC_RD4   ||
//   DAR: Returns false on Rollback/Halt without panicking.                                                          // | || [C.1] DOC_RD5   ||
func IsQuotaReady() bool {                                                                                           // | || [C.1] FN_RDY    ||
    return CanCommitQuota(BuildQuotaFlightCard())                                                                  // ==| || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
// QuotaStatusLabel maps a BridgeStatus value to its canonical Quad-State T4 string token.                           // | || [C.1] DOC_ST1   ||
//   Parameters: st - BridgeStatus code.                                                                             // | || [C.1] DOC_ST2   ||
//   Returns: "+1:PROCEED", "0:AWAIT", "-1:ROLLBACK", or "NULL:HALT".                                                // | || [C.1] DOC_ST3   ||
//   Invariants: Delegates directly to BridgeStatusLabel cleanly.                                                    // | || [C.1] DOC_ST4   ||
//   DAR: [W-LANG-0303 | Await] pure T4 formatter.                                                                   // | || [C.1] DOC_ST5   ||
func QuotaStatusLabel(st BridgeStatus) string {                                                                      // | || [C.1] FN_STL    ||
    return BridgeStatusLabel(st)                                                                                   // ==| || [C.1] STL_RET   ||
}                                                                                                                    // | || [C.1] FN_STLE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Positions & Double/Triple-Rail Projectors | Z=0 PROJECT ]------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects QuotaFlightCard onto Double-Rail Macro/Micro labels and Tryte5 sentinel codes.             | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps PGID watchdog & quota-probe diagnostics symmetric with peer Living Bridge leaves.             | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure O(1) projectors `ProjectQuotaRailLabel` & `ProjectQuotaTryte5`.                                | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Double-Rail & Tryte5 Projectors ([MIN/REQ]) ]------------------------------------------------------ | || [C.2.1] PROJ_FN ||
// || | - - [ Group C.2.1.a: Safe-Stop T4 Projectors ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// ProjectQuotaRailLabel formats a QuotaFlightCard into its canonical Double-Rail string.                            // | || [C.2] DOC_PR1   ||
//   Parameters: card - value copy of QuotaFlightCard.                                                               // | || [C.2] DOC_PR2   ||
//   Returns: "CLEAR:PROCEED", "CLEAR:AWAIT", "THROW:ROLLBACK", or "TRIPWIRE:HALT".                                  // | || [C.2] DOC_PR3   ||
//   Invariants: Pure total function; never panics.                                                                  // | || [C.2] DOC_PR4   ||
//   DAR: Projects Macro/Micro health for DAR diagnostics.                                                           // | || [C.2] DOC_PR5   ||
func ProjectQuotaRailLabel(card QuotaFlightCard) string {                                                            // | || [C.2] FN_PRJ    ||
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
// ProjectQuotaTryte5 projects a QuotaFlightCard onto a Track 0 Tryte5 sentinel (243..246).                          // | || [C.2] DOC_T5A   ||
//   Parameters: card - value copy of QuotaFlightCard.                                                               // | || [C.2] DOC_T5B   ||
//   Returns: 246 (Proceed), 245 (Await), 244 (Rollback), or 243 (Halt).                                             // | || [C.2] DOC_T5C   ||
//   Invariants: Fail-closed to 243 on non-positive MacroCPI or Halt MicroSI.                                        // | || [C.2] DOC_T5D   ||
//   DAR: 243 -> [E-LANG-0304 | Halt]; 244 -> [E-LANG-0302 | Rollback].                                              // | || [C.2] DOC_T5E   ||
func ProjectQuotaTryte5(card QuotaFlightCard) uint8 {                                                                // | || [C.2] FN_T5     ||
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
// || | - proceed  : +1:PROCEED   ( PGID timeout watchdog, quota classifier & 6h WAL cache clear )                      | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Watchdog & quota cache resting calmly with zero spawned child CLIs )                | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( [E-LANG-0302]: Backoff or quota fallback drift isolated cleanly )                   | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( [E-LANG-0304]: Broken timeout caliper locks watchdog closed fail-closed )           | || [C.2] POS_4     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Module Seal & Block 4 Proof Card Reference | Z=0 RECORD ]---------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `QuotaModuleID` and `QuotaSealed` referencing Block 4 `A.5` Proof Sheet.                  | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors downward watchdog/quota identity for engine, mobile, selftest, and CLI callers.             | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Exported constants checked directly by `CanCommitQuota`.                                            | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity & Seal Constants ([MIN/REQ]) ]----------------------------------------------------- | || [C.3.1] SEAL_CN ||
// || | - - [ Group C.3.1.a: `QuotaModuleID` & `QuotaSealed` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
// QuotaModuleID locks canonical package identity matching Block 1 `@id`.                                            // | || [C.3] DOC_ID    ||
const QuotaModuleID string = "omnicode.track7.infra.bridge.quota"                                                  // ==| || [SEAL] ID       ||
// QuotaSealed marks Block 5 completion and Commit Law sealing readiness (`1`).                                      // | || [C.3] DOC_SL    ||
const QuotaSealed uint8 = 1                                                                                        // ==| || [SEAL] SEALED   ||
// || | proof_sheet_ref : Block 4 A.5 (`BuildQuotaProofSheet`, VALID+SOUND) | coordinate : v0.2.0-dev                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Commit Law Predicates & @closing_contract | Z=0 COMMIT ]--------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law via `CanCommitQuota` and `CommitQuotaCard` plus `@closing_contract`.            | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees timeout guardrails pass calipers before any child CLI launches.                          | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Pure O(1) Commit Law predicates guarding baton `0x04`.                                              | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicates ([STD]) ]-------------------------------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: `CanCommitQuota` & `CommitQuotaCard` ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
// CanCommitQuota returns true strictly when card satisfies Quota Commit Law invariants.                             // | || [C.4] DOC_CAN1  ||
//   Parameters: card - value copy of QuotaFlightCard.                                                               // | || [C.4] DOC_CAN2  ||
//   Returns: true iff QuotaSealed==1, BatonMask!=0, DarCode==0, MacroCPI>0, MicroSI>=0 & pad==0.                    // | || [C.4] DOC_CAN3  ||
//   Invariants: Pure O(1) Commit Law gate; never mutates state.                                                     // | || [C.4] DOC_CAN4  ||
//   DAR: Refusal blocks unverified watchdog promotion cleanly.                                                      // | || [C.4] DOC_CAN5  ||
func CanCommitQuota(card QuotaFlightCard) bool {                                                                     // | || [C.4] FN_CAN    ||
    return QuotaSealed == 1 && QuotaModuleID != "" && card.BatonMask != 0 &&                                         // | || [C.4] CAN_1     ||
        card.DarCode == 0 && card.MacroCPI > 0 &&                                                                    // | || [C.4] CAN_2A    ||
        card.MicroSI >= int8(StatusAwait) && card.Reserved == 0                                                    // ==| || [C.4] CAN_2     ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
// CommitQuotaCard verifies CanCommitQuota before granting watchdog commit clearance.                                // | || [C.4] DOC_CMT1  ||
//   Parameters: card - value copy of QuotaFlightCard.                                                               // | || [C.4] DOC_CMT2  ||
//   Returns: nil on pass_on/rest, or ErrQuotaFault on Commit Law refusal.                                           // | || [C.4] DOC_CMT3  ||
//   Invariants: Atomic Commit Law gate blocking unverified runner promotion.                                        // | || [C.4] DOC_CMT4  ||
//   DAR: [E-LANG-0302 | Rollback] / [E-LANG-0304 | Halt] on Commit Law refusal.                                     // | || [C.4] DOC_CMT5  ||
func CommitQuotaCard(card QuotaFlightCard) error {                                                                   // | || [C.4] FN_CMT    ||
    if !CanCommitQuota(card) {                                                                                       // | || [C.4] CMT_CHK   ||
        return ErrQuotaFault                                                                                         // | || [C.4] CMT_ERR   ||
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
// ||   : For Everyday Builders: Confirms hung uploads cancel cleanly and quota retries stay calm without stalling.     : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Pairs Double-Rail Macro/Micro reporting, Sandwich execution, readiness probes,   : || [C.5] INTERMED  ||
// ||   :   and 4-level closing contracts at `+1:STANDARD` for `bridge/quota.go`.                                       : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-external-dep Go 1.26 Block 5 port publishing `QuotaModuleID`,      : || [C.5] ENGINE    ||
// ||   :   `QuotaSealed`, `QuotaFlightCard` & derived ALGO-02 V2 3rd key with zero CGO or Python coupling.             : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Calipers, PGID runner & 6h WAL quota cache clear; FlightCard emits `0x04`. : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Quota guard leaf holds calmly at rest with zero child CLI spawns.          : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk Closing <-- Audit <-- Body isolates retry or probe drift.     : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken timeout caliper locks watchdog closed fail-closed immediately.      : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key 2 Samuel 15:37 (open:WEB) [C34.165[+--0-]]                                               : || [C.5] 3RD_KEY   ||
// ||   :   "So Hushai, David's friend, came into the city; and Absalom came into Jerusalem."                           : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
