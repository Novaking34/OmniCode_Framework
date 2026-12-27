// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | OPEN-SOURCE-ERA CLI ORCHESTRATOR       | [Z:+1] METADATA || [Z:+1] METADATA ||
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
// || | @file          omnicode/.[open-source-era]/era/cli.go                                                           | || [M.1] FILE      ||
// || | @id            omnicode.open_source_era.era.cli                                                                 | || [M.2] ID        ||
// || | @group         omnicode.open_source_era                                                                         | || [M.2] GROUP     ||
// || | @layer         Workspace Bridge Rank 4 - CLI Conductor, Doctor Telemetry, Live Probe & Daemon Manager           | || [M.2] LAYER     ||
// || | @archetype     go_pkg | operational | std_only | zero_deps | cgo_disabled | tier_1_working                      | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ go_vault_package ] | Option A 143+1 LF = 144 B | Go 1.26                              | || [M.2] ONTOLOGY  ||
// || | - - [ Group M.1.1.b: Version, Coordinate & Provenance ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.b   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-19                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-25                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Go Seams ([MIN/REQ]) ]-------------------------------------- | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Open-Source-Era Continuity Router & .agents/ BIOS Bridge (`omni-era`)                   | || [M.4] SYSTEM    ||
// || | @role          Orchestrate doctor, sync-bios, build-models, probe, serve, daemon lifecycle & OpenCode launch    | || [M.4] ROLE      ||
// || | @maturity      Option A Living Schema (143+1 LF = 144 B; +1:STANDARD BlockUnit & WholeFile)                     | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Go 1.26.8 stdlib-only | CGO_ENABLED=0 | static_binary                                | || [M.5] PROFILE   ||
// || | @scale         O(1) subcommand dispatch cascading preflight across all internal `era` modules                   | || [M.5] SCALE     ||
// || | @format        go_vault_package                                                                                 | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> Option A 143+1 LF = 144 B                                 | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=16 | IDEAL=64 | MAX=256                                                     | || [EXT] ENVELOPE  ||
// || | @tags          domain:bridge class:go_metadata.pkg schema_tier:standard rank:4 cli:omni_era                     | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: cmd/omni-era/main.go | out: stdout/stderr + local :11435 daemon + opencode/ollama            | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; 4-level Sub->Group).     | || [M.6] INVAR 1   ||
// || |                2. Never prints raw .env API keys in `doctor`, `doctor --json`, `probe`, or daemon logs.         | || [M.6] INVAR 2   ||
// || |                3. Cascades preflight verification across all 12 internal `era` library modules cleanly.         | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Exodus 40:23                                                                                   : || [Z:-1] KJV (0)  ||
// ||   :   "And he set the bread in order upon it before the LORD; as the LORD had commanded Moses." [C11.57[-+-0-]]   : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Ezra 7:14                                                                                      : || [Z:-1] WEB (+1) ||
// ||   :   "Because you are sent of the king and his seven counselors, to inquire concerning Judah and Jerusalem,      : || [Z:-1] WEB_TXT  ||
// ||   :   according to the law of your God which is in your hand," [C50.37[-00-0]]                                    : || [Z:-1] WEB_TXT2 ||
// ||   :   Coordinates: [C11.57[-+-0-]] (Exodus 40:23) | [C50.37[-00-0]] (Ezra 7:14) dual-witness anchor               : || [Z:-1] ANCHOR   ||
// ||   : @principle     An orderly command steward verifies every table and inquiry cleanly before starting work.      : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:38c398a23ebf0f4ba803c926:e26499b1dd8cd31a07caf321f300292a0a7737a4e926e1a1      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Powers every short terminal command (`omni-era doctor`, `omni-era probe`, `gemma`,   : || [M.8] HUMAN     ||
// ||   :     `qwen`, `omni-era build-models --pull`) with clean status cards and safe background router startup.       : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Dispatches every subcommand cleanly behind `ExecuteEraCLI`, exposing redacted  : || [M.8] INTERMED  ||
// ||   :     doctor/toolchain telemetry, memory CLI, MCP server, and background daemon lifecycle under `go_metadata`.  : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Orchestrates Rank 0..3C modules cleanly behind `ExecuteEraCLI`,       : || [M.8] ENGINE    ||
// ||   :     adding JSON doctor output, live chat+tool probing, daemon stop/start, and OpenCode hot config reload.     : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=go_metadata.pkg | modules=10 | tags=24 | seal=V2 | no_leak=true                  : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, bounded Go ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.        : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | CLI Intake, Probe Pins & PODs     | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Pkg/Doc | O.2 Stdlib | O.3 Pins/Host | O.4 Types/Proof | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Go Library Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]----------------+ || [REQ] O.0 INDEX ||
// || | - [class]  go_opening.pkg : Zero-dep Go 1.26 Rank-4 CLI orchestrator & doctor HUD (`era/cli.go`).               | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Package & GoDoc     : Package doc comment + `package era` inside Block 2 (zero orphans).   | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Stdlib Firewall     : Strictly Go standard library imports (zero CGO, zero external URLs). | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Pins & Probe Caps   : Rev 5, width ladder, probe timeout, daemon wait, host & error codes. | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Types, Card & Proof : `ErrCLIGateBlocked`, `EraCLIFlightCard` & 16B `EraCLIProofSheet`.    | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Package Declaration & Dual-Audience GoDoc | Z=0 THRESHOLD ]--------------------------------------------+ || [O.1] PKG_DOC   ||
// || | DOC: WHAT - Declares `package era` Rank-4 CLI dispatcher unifying doctor, probe, daemon, memory & OpenCode.     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Block 1 pure comments and isolates CLI verbs cleanly behind injectable `io.Writer` streams.   | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Orchestrates Rank 0..3C modules under `ExecuteEraCLI` using strictly Go stdlib packages.            | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Package GoDoc & Declaration ([MIN/REQ]) ]---------------------------------------------------------- | || [O.1.1] PKG_STD ||
// || | - - [ Group O.1.1.a: Package Header Comment & Identifier ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
// Package era dispatches omni-era doctor, preflight, probe, daemon, memory, MCP & OpenCode verbs.                   // | || [O.1] PKG_DOC1  ||
package era                                                                                                          // | || [O.1] PKG_DECL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-CGO & Zero-External-Dep Stdlib Firewall | Z=0 FIREWALL ]------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Restricts imports exclusively to Go stdlib packages for CLI flags, HTTP probes & daemon signals.    | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates external CLI flag frameworks and keeps static `CGO_ENABLED=0` binaries fast to build.    | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Forbids `import "C"` and dotted remote module paths across every `omni-era` subcommand.             | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Library Import Block ([MIN/REQ]) ]-------------------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Stdlib-Only Import List ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
import (                                                                                                             // | || [O.2] IMP_OPEN  ||
    "bytes"                                                                                                          // | || [O.2] STD_BYT   ||
    "context"                                                                                                        // | || [O.2] STD_CTX   ||
    "encoding/json"                                                                                                  // | || [O.2] STD_JSON  ||
    "errors"                                                                                                         // | || [O.2] STD_ERR   ||
    "fmt"                                                                                                            // | || [O.2] STD_FMT   ||
    "io"                                                                                                             // | || [O.2] STD_IO    ||
    "net/http"                                                                                                       // | || [O.2] STD_HTTP  ||
    "os"                                                                                                             // | || [O.2] STD_OS    ||
    "os/exec"                                                                                                        // | || [O.2] STD_EXEC  ||
    "path/filepath"                                                                                                  // | || [O.2] STD_PATH  ||
    "runtime"                                                                                                        // | || [O.2] STD_RT    ||
    "strconv"                                                                                                        // | || [O.2] STD_CONV  ||
    "strings"                                                                                                        // | || [O.2] STD_STR   ||
    "syscall"                                                                                                        // | || [O.2] STD_SYS   ||
    "time"                                                                                                           // | || [O.2] STD_TIME  ||
)                                                                                                                    // | || [O.2] IMP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Revision, Probe Timeout, Daemon Wait & Host Pins | Z=0 PINS ]--------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, width ladder, MIN/IDEAL/MAX corridor, 180s probe cap, daemon wait steps & error codes. | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Ensures daemon startup polling and live model probes terminate deterministically without hangs.     | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Typed Go constants verified non-destructively by `VerifyEraCLICalipers()` inside Block 4.           | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ABI, Corridor, CLI Timing & Diagnostic Constants ([MIN/REQ]) ]------------------------------------- | || [O.3.1] CONSTS  ||
// || | - - [ Group O.3.1.a: Revision, Envelope, Probe Timeout & Error Pins ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
const (                                                                                                              // | || [O.3] PINS_B    ||
    // EraCLIInterfaceRev locks the canonical OmniCode ABI revision across omni-era CLI verbs.                       // | || [O.3] DOC_REV   ||
    EraCLIInterfaceRev uint32 = 5                                                                                  // ==| || [PIN] REV=5     ||
    // EraCLIWordMinBits locks the survival minimum binary word width (16 bits).                                     // | || [O.3] DOC_WMIN  ||
    EraCLIWordMinBits uint32 = 16                                                                                    // | || [PIN] W_MIN=16  ||
    // EraCLIWordMaxBits locks the ceiling binary word width (64 bits).                                              // | || [O.3] DOC_WMAX  ||
    EraCLIWordMaxBits uint32 = 64                                                                                    // | || [PIN] W_MAX=64  ||
    // EraCLITritMinLanes locks the survival minimum dual-rail trit count (8 trits).                                 // | || [O.3] DOC_TMIN  ||
    EraCLITritMinLanes uint32 = 8                                                                                    // | || [PIN] T_MIN=8   ||
    // EraCLITritMaxLanes locks the ceiling dual-rail trit count (32 trits).                                         // | || [O.3] DOC_TMAX  ||
    EraCLITritMaxLanes uint32 = 32                                                                                   // | || [PIN] T_MAX=32  ||
    // LiveProbeTimeout bounds live chat/tool continuity probes at 180 seconds.                                      // | || [O.3] DOC_PRB   ||
    LiveProbeTimeout time.Duration = 180 * time.Second                                                               // | || [PIN] PRB_180S  ||
    // EraCLIFallbackMinCap is the bare-minimum rescue capacity floor (16).                                          // | || [O.3] DOC_MINC  ||
    EraCLIFallbackMinCap uint32 = 16                                                                                 // | || [PIN] MIN_CAP   ||
    // EraCLIIdealCap is the default balanced workstation capacity target (64).                                      // | || [O.3] DOC_IDLC  ||
    EraCLIIdealCap uint32 = 64                                                                                       // | || [DFLT] IDEAL=64 ||
    // EraCLIMaxCap is the inclusive upper capacity ceiling (256).                                                   // | || [O.3] DOC_MAXC  ||
    EraCLIMaxCap uint32 = 256                                                                                        // | || [PIN] MAX_CAP   ||
    // EraCLIBufferCap selects the active default capacity bounded to EraCLIIdealCap.                                // | || [O.3] DOC_BUFC  ||
    EraCLIBufferCap uint32 = EraCLIIdealCap                                                                          // | || [DFLT] BUF_CAP  ||
    // DaemonBootWaitSteps bounds background router startup health polls (20 iterations).                            // | || [O.3] DOC_WAIT  ||
    DaemonBootWaitSteps int = 20                                                                                     // | || [DFLT] WAIT=20  ||
    // EraCLIElasticTier selects MIN (0) vs IDEAL (1) fallback capacity posture.                                     // | || [O.3] DOC_TIER  ||
    EraCLIElasticTier uint8 = 1                                                                                      // | || [DFLT] TIER=1   ||
    // EraCLIHostOS reports the target operating system name supplied by Go runtime.                                 // | || [O.3] DOC_HOS   ||
    EraCLIHostOS string = runtime.GOOS                                                                               // | || [HOST] OS       ||
    // EraCLIHostArch reports the target CPU architecture name supplied by Go runtime.                               // | || [O.3] DOC_HARCH ||
    EraCLIHostArch string = runtime.GOARCH                                                                           // | || [HOST] ARCH     ||
    // EraCLIErrOk marks a clean zero-error CLI diagnostic code (0).                                                 // | || [O.3] DOC_E0    ||
    EraCLIErrOk uint16 = 0                                                                                           // | || [ERR] OK=0      ||
    // EraCLIErrFault marks a recoverable subcommand or usage fault [E-ERA-0401] (1).                                // | || [O.3] DOC_E1    ||
    EraCLIErrFault uint16 = 1                                                                                        // | || [ERR] FAULT=1   ||
    // EraCLIErrTripwire marks a fail-closed CLI preflight halt [E-ERA-0402] (2).                                    // | || [O.3] DOC_E2    ||
    EraCLIErrTripwire uint16 = 2                                                                                   // ==| || [ERR] TRIP=2    ||
)                                                                                                                    // | || [O.3] PINS_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: CLI Sentinel Error, Flight Card & 16B Proof Sheet | Z=0 ONTOLOGY ]-------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `ErrCLIGateBlocked`, `EraCLIFlightCard` & 16B `EraCLIProofSheet` for Rank-4 orchestration.  | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Anchors fail-closed CLI gating and Block 4 -> Block 5 earned-baton telemetry cleanly.               | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `EraCLIProofSheet` seals 16 bytes in Block 4 `A.5`; `EraCLIFlightCard` gates Block 5 commits.       | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: CLI Flight Card, Proof Sheet & Sentinel Error ([STD]) ]-------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: Value-Typed CLI Ontology & Sentinel Error ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
// ErrCLIGateBlocked signals a failed cascading preflight gate before CLI execution [E-ERA-0402].                    // | || [O.4] DOC_ERR   ||
var ErrCLIGateBlocked = errors.New("omni-era CLI blocked by Block 4 preflight gate")                                 // | || [O.4] ERR_VAR   ||
// EraCLIFlightCard captures Block 5 Sandwich execution state & dual-rail telemetry for cli.go.                      // | || [O.4] DOC_FC    ||
type EraCLIFlightCard struct {                                                                                       // | || [O.4] FC_DEF    ||
    // BatonMask records earned readiness bits (`0x01` when Block 4 proof clears).                                   // | || [O.4] FC_D1     ||
    BatonMask uint32                                                                                                 // | || [POD] BATON     ||
    // DarCode stores 0 on clean pass or a non-zero diagnostic code on refusal.                                      // | || [O.4] FC_D2     ||
    DarCode uint32                                                                                                   // | || [POD] DAR       ||
    // MacroCPI tracks outer ground clarity (+1, 0, -1, -2).                                                         // | || [O.4] FC_D3     ||
    MacroCPI int8                                                                                                    // | || [POD] MACRO     ||
    // MicroSI tracks inner CLI verdict (+1, 0, -1, -2).                                                             // | || [O.4] FC_D4     ||
    MicroSI int8                                                                                                     // | || [POD] MICRO     ||
    // Reserved stays 0 to preserve explicit struct alignment symmetry.                                              // | || [O.4] FC_D5     ||
    Reserved uint16                                                                                                  // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
// EraCLIProofSheet is a 16-byte value POD sealing Block 4 CLI criteria & earned ladder baton.                       // | || [O.4] DOC_PS    ||
type EraCLIProofSheet struct {                                                                                       // | || [O.4] PS_DEF    ||
    // EarnedBaton is non-zero strictly when Validity > 0 and T4Verdict >= 0 (bytes 0..3).                           // | || [O.4] PS_D1     ||
    EarnedBaton uint32                                                                                               // | || [POD] PS_BATON  ||
    // CriteriaMask holds the 4-bit section pass bitmask (0x000F clean; bytes 4..5).                                 // | || [O.4] PS_D2     ||
    CriteriaMask uint16                                                                                              // | || [POD] PS_MASK   ||
    // EscalationCode maps faults to EraCLIErrOk/Fault/Tripwire [E-ERA-0401..0402] (6..7).                           // | || [O.4] PS_D3     ||
    EscalationCode uint16                                                                                            // | || [POD] PS_ESC    ||
    // Sec1Verify records Section 1 Always-Pass caliper verdict (+1/-1/-2; byte 8).                                  // | || [O.4] PS_D4     ||
    Sec1Verify int8                                                                                                  // | || [POD] PS_SEC1   ||
    // Sec2Validate records Section 2 Never-Fail preflight verdict (+1/-1; byte 9).                                  // | || [O.4] PS_D5     ||
    Sec2Validate int8                                                                                                // | || [POD] PS_SEC2   ||
    // Sec3Triad records Section 3 Triad-Gate live verdict (+1/0/-1/-2; byte 10).                                    // | || [O.4] PS_D6     ||
    Sec3Triad int8                                                                                                   // | || [POD] PS_SEC3   ||
    // Sec4Emerge records Section 4 Emergence readiness verdict (+1/-1; byte 11).                                    // | || [O.4] PS_D7     ||
    Sec4Emerge int8                                                                                                  // | || [POD] PS_SEC4   ||
    // Validity records structural validity (+1 valid, -1 invalid, -2 halt; byte 12).                                // | || [O.4] PS_D8     ||
    Validity int8                                                                                                    // | || [POD] PS_VALID  ||
    // Soundness records runtime soundness (+1 full, 0 await, -1 fault; byte 13).                                    // | || [O.4] PS_D9     ||
    Soundness int8                                                                                                   // | || [POD] PS_SOUND  ||
    // T4Verdict holds the monotone meet across all four sections (+1/0/-1/-2; byte 14).                             // | || [O.4] PS_D10    ||
    T4Verdict int8                                                                                                   // | || [POD] PS_T4     ||
    // Reserved stays 0 to preserve explicit 16-byte alignment symmetry (byte 15).                                   // | || [O.4] PS_D11    ||
    Reserved uint8                                                                                                   // | || [POD] PS_PAD    ||
}                                                                                                                  // ==| || [POD] END_PS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Unifies status checks, model building, live probing, and OpenCode launch in one tool.  : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Locks stdlib imports, 180s probe bounds, `EraCLIFlightCard`, and 16B             : || [O.5] INTERMED  ||
// ||   :   `EraCLIProofSheet` cleanly inside Block 2 ahead of Block 3 doctor/daemon/CLI dispatchers.                   : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rank-4 CLI intake (`CGO_ENABLED=0`, `egress=true`) keeping     : || [O.5] ENGINE    ||
// ||   :   every verb testable through injected `io.Writer` streams and cascading 12-rank Block 4 preflight gates.     : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=go_opening.pkg | wx_safe=true | zero_deps=true | cgo=false | python=false               : || [O.6] POSTURE   ||
// ||   : @intake_posture+ egress=true | read_only=false | no_leak=true | audience=tri                                  : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ schema_tier=standard | subsections=4 | groups=4                                              : || [O.6] POSTURE++ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Doctor, Probe, Daemon & OpenCode Runner   | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] Doctor & Preflight | [B.2] Probe & Daemon | [B.3] CLI Router | [B.4] WHY     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] go_body.pkg : Zero-dep Rank-4 CLI dispatcher, doctor HUD, probe & daemon lifecycle (`era/cli.go`).    | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Doctor/Preflight : `runDoctor()` (--json support) & cascading `runPreflight()` reporter.     | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Probe & Daemon   : `runProbe()`, `runBuildModels()`, `runServe()`, `ensure/stop-daemon`.     | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   CLI Router       : `runOpenCodeCLI()` + `RunCLI()` dispatcher & version helpers.             | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Audience WHY : Rank-4 orchestration boundary yielding cleanly across BODY --> AUDIT.     | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Doctor Telemetry HUD (--json) & Cascading Preflight Reporter | Z=0 DIAGNOSTICS ]--------------+ || [B.1] DOCTOR    ||
// || | DOC: WHAT - Emits secret-free hardware, toolchain, provider & local model health plus 12-rank preflight checks. | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Gives builders instant visibility into RAM, GPU, Ollama, SQLite, Asciidoctor & `omnicheck` state.   | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Builds `DoctorReport` emitting compact human HUD or machine-readable `--json` into `io.Writer`.     | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Preflight Sweep & Doctor Telemetry Builder ([MIN/REQ]) ]------------------------------------------- | || [B.1.1] DOC_FN  ||
// || | - - [ Group B.1.1.a: Cascading 12-Rank Preflight & Doctor HUD ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
func runPreflight(stdout io.Writer) int {                                                                            // | || [B.1] FN_PF     ||
    checks := []struct {                                                                                             // | || [B.1] MK_CHKS   ||
        name string                                                                                                  // | || [B.1] C_NM      ||
        err  error                                                                                                   // | || [B.1] C_ERR     ||
    }{                                                                                                               // | || [B.1] C_BODY    ||
        {"rank0_types_preflight", PreflightTypes()},                                                                 // | || [B.1] PF_0      ||
        {"rank1_guard_preflight", PreflightGuard()},                                                                 // | || [B.1] PF_1      ||
        {"rank2_bios_bridge_preflight", PreflightBIOSBridge()},                                                      // | || [B.1] PF_2      ||
        {"rank2b_memory_preflight", PreflightMemory()},                                                              // | || [B.1] PF_2B     ||
        {"rank2c_cognition_preflight", PreflightCognition()},                                                        // | || [B.1] PF_2C     ||
        {"rank2d_toolbelt_preflight", PreflightToolbelt()},                                                          // | || [B.1] PF_2D     ||
        {"rank2e_transcript_preflight", PreflightTranscript()},                                                      // | || [B.1] PF_2E     ||
        {"rank2f_context_sync_preflight", PreflightContextSync()},                                                   // | || [B.1] PF_2F     ||
        {"rank3a_proxy_adapt_preflight", PreflightProxyAdapt()},                                                     // | || [B.1] PF_3A     ||
        {"rank3b_proxy_preflight", PreflightProxy()},                                                                // | || [B.1] PF_3B     ||
        {"rank3c_memory_mcp_preflight", PreflightMemoryMCP()},                                                       // | || [B.1] PF_3C     ||
        {"rank4_cli_preflight", PreflightEraCLI()},                                                                  // | || [B.1] PF_4      ||
    }                                                                                                                // | || [B.1] END_CHKS  ||
    failed := 0                                                                                                      // | || [B.1] VAR_FL    ||
    for _, c := range checks {                                                                                       // | || [B.1] LP_CHK    ||
        if c.err != nil {                                                                                            // | || [B.1] HIT_ERR   ||
            failed++                                                                                                 // | || [B.1] INC_FL    ||
            _, _ = fmt.Fprintf(stdout, "[FAIL] %-30s %v\n", c.name, c.err)                                           // | || [B.1] PRT_FL    ||
        } else {                                                                                                     // | || [B.1] EL_OK     ||
            _, _ = fmt.Fprintf(stdout, "[PASS] %-30s READY\n", c.name)                                               // | || [B.1] PRT_OK    ||
        }                                                                                                            // | || [B.1] END_IF    ||
    }                                                                                                                // | || [B.1] END_LP    ||
    if failed > 0 {                                                                                                  // | || [B.1] CHK_FL    ||
        _, _ = fmt.Fprintf(stdout, "PREFLIGHT: -1:ROLLBACK (%d/%d failed)\n", failed, len(checks))                   // | || [B.1] SUM_FL    ||
        return ExitRollback                                                                                          // | || [B.1] RET_FL    ||
    }                                                                                                                // | || [B.1] END_CFL   ||
    _, _ = fmt.Fprintf(stdout, "PREFLIGHT: +1:PROCEED (%d/%d passed)\n", len(checks), len(checks))                   // | || [B.1] SUM_OK    ||
    return ExitProceed                                                                                               // | || [B.1] RET_OK    ||
}                                                                                                                    // | || [B.1] FN_PFE    ||
                                                                                                                     // | || [B.1] SP_1      ||
func buildDoctorReport(paths WorkspacePaths, ladder LadderDoc) DoctorReport {                                        // | || [B.1] FN_BDR    ||
    mem := ProbeMemoryCorridor("", ladder.Block2.HardwareGuards, ladder.Block2.EnvelopePolicy)                       // | || [B.1] PRB_M     ||
    gpu := ProbePassiveDGPU("", ladder.Block2.HardwareGuards)                                                        // | || [B.1] PRB_G     ||
    host, port := resolveHostPort(paths, ladder)                                                                     // | || [B.1] RES_HP    ||
    routerURL := fmt.Sprintf("http://%s:%d/health", host, port)                                                      // | || [B.1] MK_RURL   ||
    routerAlive := probeHTTPHealth(routerURL)                                                                        // | || [B.1] PRB_R     ||
    proxy := NewContinuityProxy(paths, ladder)                                                                       // | || [B.1] MK_PRX    ||
    tags := proxy.fetchLocalOllamaTags(context.Background())                                                         // | || [B.1] GET_TAG   ||
    tagsURL := strings.TrimRight(proxy.ollamaBaseURL(), "/") + "/api/tags"                                           // | || [B.1] OLL_URL   ||
    ollAlive := len(tags) > 0 || probeHTTPHealth(tagsURL)                                                            // | || [B.1] CHK_OA    ||
    gemVal, gemSet := LookupEnvSecret(paths.DotEnvPath, "GEMINI_API_KEY")                                            // | || [B.1] LK_GEM    ||
    ollVal, ollSet := LookupEnvSecret(paths.DotEnvPath, "OLLAMA_API_KEY")                                            // | || [B.1] LK_OLL    ||
    orVal, orSet := LookupEnvSecret(paths.DotEnvPath, "OPENROUTER_API_KEY")                                          // | || [B.1] LK_OR     ||
    ocVal, ocSet := LookupEnvSecret(paths.DotEnvPath, "OPENCODE_API_KEY")                                            // | || [B.1] LK_OC     ||
    gcpProj := LookupEnvValue(paths.DotEnvPath, "GOOGLE_CLOUD_PROJECT", "")                                          // | || [B.1] LK_GCPP   ||
    gcpLoc := LookupEnvValue(paths.DotEnvPath, "GOOGLE_CLOUD_LOCATION", "us-central1")                               // | || [B.1] LK_GCPL   ||
    memStat := proxy.Memory.Status()                                                                                 // | || [B.1] LD_MSTAT  ||
    hostCal, hasHost := ReadHostCalibration(paths.AgentsDir)                                                         // | || [B.1] RD_HCAL   ||
    opSum, _ := ReadActiveOperatorSummary(paths.AgentsDir)                                                           // | || [B.1] RD_OP     ||
    opLabel := fmt.Sprintf("%s (%s / %s)", opSum.FullName, opSum.Handle, opSum.AuthorityTier)                        // | || [B.1] MK_OPL    ||
    overall := "+1:CLEAR"                                                                                            // | || [B.1] DEF_ST    ||
    if !ollAlive || mem.T4State == "-1:ROLLBACK" || gpu.T4State == "0:CATCH" {                                       // | || [B.1] CHK_CAT   ||
        overall = "0:CATCH"                                                                                          // | || [B.1] SET_CAT   ||
    }                                                                                                                // | || [B.1] END_CAT   ||
    _, ocErr := os.Stat(filepath.Join(paths.OmnicodeDir, "target", "release", "omnicheck"))                          // | || [B.1] CHK_OMNC  ||
    rep := DoctorReport{                                                                                             // | || [B.1] MK_REP    ||
        RepoRoot:            paths.RepoRoot,                                                                         // | || [B.1] F_ROOT    ||
        EraDir:              paths.EraDir,                                                                           // | || [B.1] F_ERA     ||
        RouterURL:           routerURL,                                                                              // | || [B.1] F_RURL    ||
        RouterAlive:         routerAlive,                                                                            // | || [B.1] F_RALV    ||
        OllamaVersion:       captureCmdVersion("ollama", "--version"),                                               // | || [B.1] F_OVER    ||
        OllamaAlive:         ollAlive,                                                                               // | || [B.1] F_OALV    ||
        OllamaModels:        len(tags),                                                                              // | || [B.1] F_OMOD    ||
        OpenCodeVersion:     captureCmdVersion("opencode", "--version"),                                             // | || [B.1] F_OCV     ||
        AgentsCLIVersion:    captureCmdVersion("agents-cli", "--version"),                                           // | || [B.1] F_ACLI    ||
        AsciidoctorVersion:  captureCmdVersion("asciidoctor", "--version"),                                          // | || [B.1] F_ADOC    ||
        SQLiteVersion:       captureCmdVersion("sqlite3", "--version"),                                              // | || [B.1] F_SQLV    ||
        SQLiteFTS5Ready:     proxy.Memory.UseSQLite,                                                                 // | || [B.1] F_FTS5    ||
        OmnicheckReady:      ocErr == nil,                                                                           // | || [B.1] F_OMNC    ||
        GoogleCloudProject:  gcpProj,                                                                                // | || [B.1] F_GCPP    ||
        GoogleCloudLocation: gcpLoc,                                                                                 // | || [B.1] F_GCPL    ||
        GoogleADCReady:      ProbeGoogleADCReady(),                                                                  // | || [B.1] F_GADC    ||
        MemoryEntries:       memStat.EntriesCount,                                                                   // | || [B.1] F_MENT    ||
        MemoryCorpusChunks:  memStat.CorpusChunks,                                                                   // | || [B.1] F_MCHK    ||
        MemoryCacheHits:     memStat.CacheHits,                                                                      // | || [B.1] F_MHIT    ||
        ActiveOperator:      opLabel,                                                                                // | || [B.1] F_OPER    ||
        KeysRedacted: map[string]string{                                                                             // | || [B.1] F_KEYS    ||
            "GEMINI_API_KEY":     RedactKeyTelemetry(gemVal, gemSet),                                                // | || [B.1] K_GEM     ||
            "OLLAMA_API_KEY":     RedactKeyTelemetry(ollVal, ollSet),                                                // | || [B.1] K_OLL     ||
            "OPENROUTER_API_KEY": RedactKeyTelemetry(orVal, orSet),                                                  // | || [B.1] K_OR      ||
            "OPENCODE_API_KEY":   RedactKeyTelemetry(ocVal, ocSet),                                                  // | || [B.1] K_OC      ||
        },                                                                                                           // | || [B.1] END_K     ||
        Gemma4Ready:  containsTag(tags, "silas-gemma4-e4b") || containsTag(tags, "gemma4:e4b"),                      // | || [B.1] F_GEM     ||
        Qwen35Ready:  containsTag(tags, "silas-qwen35-9b") || containsTag(tags, "qwen3.5:9b"),                       // | || [B.1] F_QWN     ||
        Memory:          mem,                                                                                        // | || [B.1] F_MEM     ||
        GPU:             gpu,                                                                                        // | || [B.1] F_GPU     ||
        ActiveCooldowns: proxy.ActiveCooldowns(),                                                                    // | || [B.1] F_COOL    ||
        DoctorStatus:    overall,                                                                                    // | || [B.1] F_STAT    ||
    }                                                                                                                // | || [B.1] END_REP   ||
    if hasHost {                                                                                                     // | || [B.1] CHK_HST   ||
        rep.Host = &hostCal                                                                                          // | || [B.1] SET_HST   ||
    }                                                                                                                // | || [B.1] END_HST   ||
    if raw, err := os.ReadFile(filepath.Join(paths.StateDir, "last_route.json")); err == nil {                       // | || [B.1] RD_LR     ||
        var lr RouteReceipt                                                                                          // | || [B.1] VAR_LR    ||
        if json.Unmarshal(raw, &lr) == nil && lr.ActiveRungID != "" {                                                // | || [B.1] PAR_LR    ||
            rep.LastRoute = &lr                                                                                      // | || [B.1] SET_LR    ||
        }                                                                                                            // | || [B.1] END_PLR   ||
    }                                                                                                                // | || [B.1] END_RLR   ||
    return rep                                                                                                       // | || [B.1] RET_REP   ||
}                                                                                                                    // | || [B.1] FN_BDRE   ||
                                                                                                                     // | || [B.1] SP_2      ||
func runDoctor(paths WorkspacePaths, ladder LadderDoc, args []string, stdout io.Writer) int {                        // | || [B.1] FN_DOC    ||
    asJSON := false                                                                                                  // | || [B.1] VAR_JS    ||
    for _, a := range args {                                                                                         // | || [B.1] LP_ARG    ||
        if a == "--json" {                                                                                           // | || [B.1] HIT_JS    ||
            asJSON = true                                                                                            // | || [B.1] SET_JS    ||
        }                                                                                                            // | || [B.1] END_JS    ||
    }                                                                                                                // | || [B.1] END_LP    ||
    rep := buildDoctorReport(paths, ladder)                                                                          // | || [B.1] DO_BDR    ||
    if asJSON {                                                                                                      // | || [B.1] CHK_JS    ||
        raw, _ := json.MarshalIndent(rep, "", "  ")                                                                  // | || [B.1] MAR_JS    ||
        _, _ = fmt.Fprintln(stdout, string(raw))                                                                     // | || [B.1] PRT_JS    ||
        return ExitProceed                                                                                           // | || [B.1] RET_JS    ||
    }                                                                                                                // | || [B.1] END_CJS   ||
    _, _ = fmt.Fprintln(stdout, "=== OMNI-ERA CONTINUITY DOCTOR ===")                                                // | || [B.1] H_1       ||
    _, _ = fmt.Fprintf(stdout, "  Repo Root         : %s\n", rep.RepoRoot)                                           // | || [B.1] H_2       ||
    _, _ = fmt.Fprintf(stdout, "  Era Substrate     : %s\n", rep.EraDir)                                             // | || [B.1] H_3       ||
    _, _ = fmt.Fprintf(stdout, "  Hardware Guard    : %s (%s)\n",                                                    // | || [B.1] H_4A      ||
        rep.Memory.T4State, rep.Memory.Note)                                                                         // | || [B.1] H_4B      ||
    ep := ladder.Block2.EnvelopePolicy                                                                               // | || [B.1] GET_EP    ||
    _, _ = fmt.Fprintf(                                                                                              // | || [B.1] H_4C      ||
        stdout, "  MIN/IDEAL/MAX     : local=%d/%d/%d ctx (tier=%s compact@%d) | cloud=%d/%d/%d\n",                  // | || [B.1] H_4D      ||
        ep.LocalContext.Min, ep.LocalContext.Ideal, ep.LocalContext.Max,                                             // | || [B.1] H_4E      ||
        rep.Memory.ActiveTier, rep.Memory.CompactAtTokens,                                                           // | || [B.1] H_4F      ||
        ep.CloudContext.Min, ep.CloudContext.Ideal, ep.CloudContext.Max,                                             // | || [B.1] H_4G      ||
    )                                                                                                                // | || [B.1] H_4H      ||
    if rep.Host != nil && rep.Host.Calibrated {                                                                      // | || [B.1] CHK_HPR   ||
        h := rep.Host                                                                                                // | || [B.1] GET_HPR   ||
        _, _ = fmt.Fprintf(                                                                                          // | || [B.1] H_HST1    ||
            stdout, "  Host Topology     : %s | %dC/%dT (%dP+%dE, rec=%d thr) | dram_less=%t\n",                     // | || [B.1] H_HST2    ||
            h.HostModel, h.PhysicalCores, h.LogicalThreads, h.PerformanceCores,                                      // | || [B.1] H_HST3    ||
            h.EfficiencyCores, h.RecommendedThreads, h.NVMeDRAMLess,                                                 // | || [B.1] H_HST4    ||
        )                                                                                                            // | || [B.1] H_HSTE    ||
    }                                                                                                                // | || [B.1] END_HPR   ||
    _, _ = fmt.Fprintf(                                                                                              // | || [B.1] H_5A      ||
        stdout, "  dGPU Passive RTD3 : %s (%s | usable=%d | floor=%d | %s)\n",                                       // | || [B.1] H_5B      ||
        rep.GPU.RuntimeStatus, rep.GPU.PCIBusID, rep.GPU.UsableComputeMB,                                            // | || [B.1] H_5C      ||
        rep.GPU.DisplayFloorMB, rep.GPU.Note,                                                                        // | || [B.1] H_5D      ||
    )                                                                                                                // | || [B.1] H_5E      ||
    _, _ = fmt.Fprintf(stdout, "  Router Daemon     : %s (alive=%t)\n",                                              // | || [B.1] H_6A      ||
        rep.RouterURL, rep.RouterAlive)                                                                              // | || [B.1] H_6B      ||
    _, _ = fmt.Fprintf(stdout, "  Ollama Local      : %s (alive=%t, models=%d)\n",                                   // | || [B.1] H_7A      ||
        rep.OllamaVersion, rep.OllamaAlive, rep.OllamaModels)                                                        // | || [B.1] H_7B      ||
    _, _ = fmt.Fprintf(stdout, "  OpenCode CLI      : %s\n", rep.OpenCodeVersion)                                    // | || [B.1] H_8       ||
    _, _ = fmt.Fprintf(stdout, "  Google Agents CLI : %s\n", rep.AgentsCLIVersion)                                   // | || [B.1] H_8B      ||
    _, _ = fmt.Fprintf(                                                                                              // | || [B.1] H_8P0     ||
        stdout, "  Toolchain Parity  : asciidoctor=%s | sqlite3=%s(fts5=%t) | omnicheck=%t\n",                       // | || [B.1] H_8P1     ||
        rep.AsciidoctorVersion, rep.SQLiteVersion, rep.SQLiteFTS5Ready, rep.OmnicheckReady,                          // | || [B.1] H_8P2     ||
    )                                                                                                                // | || [B.1] H_8PE     ||
    gcpDisplay := rep.GoogleCloudProject                                                                             // | || [B.1] GET_GCP   ||
    if gcpDisplay == "" {                                                                                            // | || [B.1] CHK_GCP   ||
        gcpDisplay = "UNSET"                                                                                         // | || [B.1] DEF_GCP   ||
    }                                                                                                                // | || [B.1] END_GCP   ||
    _, _ = fmt.Fprintf(stdout, "  Google Cloud      : project=%s | region=%s | adc=%t\n",                            // | || [B.1] H_8C      ||
        gcpDisplay, rep.GoogleCloudLocation, rep.GoogleADCReady)                                                     // | || [B.1] H_8D      ||
    if rep.ActiveOperator != "" {                                                                                    // | || [B.1] CHK_OP    ||
        _, _ = fmt.Fprintf(stdout, "  Active Operator   : %s\n", rep.ActiveOperator)                                 // | || [B.1] H_8OP     ||
    }                                                                                                                // | || [B.1] END_OP    ||
    _, _ = fmt.Fprintf(stdout, "  Memory Index      : entries=%d | chunks=%d | cache_hits=%d\n",                     // | || [B.1] H_8E      ||
        rep.MemoryEntries, rep.MemoryCorpusChunks, rep.MemoryCacheHits)                                              // | || [B.1] H_8F      ||
    _, _ = fmt.Fprintf(stdout, "  Online Keys (.env): GEMINI=%s | OLLAMA=%s | OR=%s | OC=%s\n",                      // | || [B.1] H_9A      ||
        rep.KeysRedacted["GEMINI_API_KEY"], rep.KeysRedacted["OLLAMA_API_KEY"],                                      // | || [B.1] H_9B      ||
        rep.KeysRedacted["OPENROUTER_API_KEY"], rep.KeysRedacted["OPENCODE_API_KEY"])                                // | || [B.1] H_9C      ||
    _, _ = fmt.Fprintf(stdout, "  Local Multimodal  : gemma4_ready=%t | qwen3.5_9b_ready=%t\n",                      // | || [B.1] H_10A     ||
        rep.Gemma4Ready, rep.Qwen35Ready)                                                                            // | || [B.1] H_10B     ||
    if rep.LastRoute != nil {                                                                                        // | || [B.1] CHK_LR    ||
        lr := rep.LastRoute                                                                                          // | || [B.1] GET_LR    ||
        _, _ = fmt.Fprintf(stdout, "  Last Route        : rung=%s loc=%s model=%s down=%t t4=%s\n",                  // | || [B.1] H_11A     ||
            lr.ActiveRungID, lr.ActiveLocation, lr.ModelUsed, lr.FellDown, lr.T4State)                               // | || [B.1] H_11B     ||
    }                                                                                                                // | || [B.1] END_LR    ||
    _, _ = fmt.Fprintf(stdout, "  Doctor Status     : %s\n", rep.DoctorStatus)                                       // | || [B.1] H_12      ||
    return ExitProceed                                                                                               // | || [B.1] RET_DOC   ||
}                                                                                                                    // | || [B.1] FN_DOCE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.2: <Triangle> Live Inference Probe, Model Builder & Daemon Lifecycle | Z=0 OPS ]--------------------------+ || [B.2] OPS       ||
// || | DOC: WHAT - Runs live chat/tool probes, pulls/builds calibrated Ollama tags, and starts/stops `:11435` daemon.  | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Provides one-command operational verification and clean background lifecycle management.            | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Drives `/v1/chat/completions` with bounded timeouts and PID-tracked loopback daemon controls.       | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Live Probe, Model Calibration & Router Daemon Controls ([MIN/REQ]) ]------------------------------- | || [B.2.1] OPS_FN  ||
// || | - - [ Group B.2.1.a: Probe Verification, Ollama Tag Builds & Daemon Lifecycle ] - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
func runSyncBIOS(paths WorkspacePaths, ladder LadderDoc, stdout, stderr io.Writer) int {                             // | || [B.2] FN_SB     ||
    rep, err := ExecuteBIOSSync(paths, ladder, true)                                                                 // | || [B.2] DO_SB     ||
    if err != nil {                                                                                                  // | || [B.2] CHK_SB    ||
        _, _ = fmt.Fprintf(stderr, "sync-bios failed: %v\n", err)                                                    // | || [B.2] ERR_SB    ||
        return ExitRollback                                                                                          // | || [B.2] RET_SBE   ||
    }                                                                                                                // | || [B.2] END_SB    ||
    _, _ = fmt.Fprintf(                                                                                              // | || [B.2] PRT_SB1   ||
        stdout, "BIOS Sync: +1:PROCEED | AGENTS.md=%d B (chg=%t) | skills=%d | boot=%t | tail=%t\n",                 // | || [B.2] PRT_SB1B  ||
        rep.AgentsMDBytes, rep.AgentsMDChanged, len(rep.SkillsLinked),                                               // | || [B.2] PRT_SB2   ||
        rep.BootCardCaptured, rep.TailCueCaptured,                                                                   // | || [B.2] PRT_SB2B  ||
    )                                                                                                                // | || [B.2] PRT_SB2E  ||
    _, _ = fmt.Fprintf(stdout, "  Era Config : %s\n", rep.EraOpenCodeJSON)                                           // | || [B.2] PRT_SB3   ||
    if rep.UserOpenCodeJSON != "" {                                                                                  // | || [B.2] CHK_UC    ||
        _, _ = fmt.Fprintf(stdout, "  User Config: %s\n", rep.UserOpenCodeJSON)                                      // | || [B.2] PRT_UC    ||
    }                                                                                                                // | || [B.2] END_UC    ||
    if tRep, tErr := NewTranscriptEngine(paths).SyncOpenCodeTranscripts(false); tErr == nil {                        // | || [B.2] SYN_TRN   ||
        _, _ = fmt.Fprintf(stdout, "  Transcripts: %s (sessions=%d, chg=%d)\n",                                      // | || [B.2] PRT_TR1   ||
            tRep.IndexPath, tRep.SessionsRendered, tRep.SessionsChanged)                                             // | || [B.2] PRT_TR2   ||
    }                                                                                                                // | || [B.2] END_TRN   ||
    return ExitProceed                                                                                               // | || [B.2] RET_SB    ||
}                                                                                                                    // | || [B.2] FN_SBE    ||
                                                                                                                     // | || [B.2] SP_1      ||
func runBuildModels(paths WorkspacePaths, args []string, stdout, stderr io.Writer) int {                             // | || [B.2] FN_BM     ||
    doPull := false                                                                                                  // | || [B.2] VAR_PL    ||
    for _, a := range args {                                                                                         // | || [B.2] LP_BM     ||
        if a == "--pull" {                                                                                           // | || [B.2] HIT_PL    ||
            doPull = true                                                                                            // | || [B.2] SET_PL    ||
        }                                                                                                            // | || [B.2] END_PL    ||
    }                                                                                                                // | || [B.2] END_LP    ||
    mfGem := filepath.Join(paths.ModelfilesDir, "Modelfile.silas-gemma4-e4b")                                        // | || [B.2] MF_GEM    ||
    mfQwn := filepath.Join(paths.ModelfilesDir, "Modelfile.silas-qwen35-9b")                                         // | || [B.2] MF_QWN    ||
    pairs := []struct{ baseTag, customTag, modelfile string }{                                                       // | || [B.2] MK_PR     ||
        {"gemma4:e4b", "silas-gemma4-e4b", mfGem},                                                                   // | || [B.2] PR_GEM    ||
        {"qwen3.5:9b", "silas-qwen35-9b", mfQwn},                                                                    // | || [B.2] PR_QWN    ||
    }                                                                                                                // | || [B.2] END_PR    ||
    for _, item := range pairs {                                                                                     // | || [B.2] LP_IT     ||
        if doPull {                                                                                                  // | || [B.2] CHK_PL    ||
            _, _ = fmt.Fprintf(stdout, "[pull] ollama pull %s ...\n", item.baseTag)                                  // | || [B.2] PRT_PL    ||
            cmd := exec.Command("ollama", "pull", item.baseTag)                                                      // | || [B.2] CMD_PL    ||
            cmd.Stdout, cmd.Stderr = stdout, stderr                                                                  // | || [B.2] IO_PL     ||
            if err := cmd.Run(); err != nil {                                                                        // | || [B.2] RUN_PL    ||
                _, _ = fmt.Fprintf(stderr, "ollama pull %s failed: %v\n", item.baseTag, err)                         // | || [B.2] ERR_PL    ||
                return ExitRollback                                                                                  // | || [B.2] RET_PLE   ||
            }                                                                                                        // | || [B.2] END_RPL   ||
        }                                                                                                            // | || [B.2] END_CPL   ||
        _, _ = fmt.Fprintf(stdout, "[create] ollama create %s -f %s\n",                                              // | || [B.2] PRT_CR    ||
            item.customTag, item.modelfile)                                                                          // | || [B.2] PRT_CR2   ||
        cmd := exec.Command("ollama", "create", item.customTag, "-f", item.modelfile)                                // | || [B.2] CMD_CR    ||
        cmd.Stdout, cmd.Stderr = stdout, stderr                                                                      // | || [B.2] IO_CR     ||
        if err := cmd.Run(); err != nil {                                                                            // | || [B.2] RUN_CR    ||
            _, _ = fmt.Fprintf(stderr, "ollama create %s failed: %v\n", item.customTag, err)                         // | || [B.2] ERR_CR    ||
            return ExitRollback                                                                                      // | || [B.2] RET_CRE   ||
        }                                                                                                            // | || [B.2] END_RCR   ||
    }                                                                                                                // | || [B.2] END_LP2   ||
    _, _ = fmt.Fprintln(stdout, "Models Ready: +1:PROCEED (silas-gemma4-e4b, silas-qwen35-9b)")                      // | || [B.2] PRT_OK    ||
    return ExitProceed                                                                                               // | || [B.2] RET_BM    ||
}                                                                                                                    // | || [B.2] FN_BME    ||
                                                                                                                     // | || [B.2] SP_2      ||
func runProbe(paths WorkspacePaths, ladder LadderDoc, args []string, stdout, stderr io.Writer) int {                 // | || [B.2] FN_PRB    ||
    family := "gemma"                                                                                                // | || [B.2] DEF_FAM   ||
    withTools := false                                                                                               // | || [B.2] DEF_TL    ||
    for i := 0; i < len(args); i++ {                                                                                 // | || [B.2] LP_PRB    ||
        switch {                                                                                                     // | || [B.2] SW_ARG    ||
        case args[i] == "--family" && i+1 < len(args):                                                               // | || [B.2] CS_F1     ||
            family = strings.ToLower(strings.TrimSpace(args[i+1]))                                                   // | || [B.2] SET_F1    ||
            i++                                                                                                      // | || [B.2] INC_I     ||
        case strings.HasPrefix(args[i], "--family="):                                                                // | || [B.2] CS_F2     ||
            family = strings.ToLower(strings.TrimSpace(strings.TrimPrefix(args[i], "--family=")))                    // | || [B.2] SET_F2    ||
        case args[i] == "--with-tools":                                                                              // | || [B.2] CS_TL     ||
            withTools = true                                                                                         // | || [B.2] SET_TL    ||
        }                                                                                                            // | || [B.2] END_SW    ||
    }                                                                                                                // | || [B.2] END_LP    ||
    if code := runEnsureDaemon(paths, ladder, io.Discard, stderr); code != ExitProceed {                             // | || [B.2] ENS_DM    ||
        return code                                                                                                  // | || [B.2] RET_ED    ||
    }                                                                                                                // | || [B.2] END_ED    ||
    reqModel := familyToRouterModel(family)                                                                          // | || [B.2] MAP_MOD   ||
    payloadMap := buildProbePayload(reqModel, withTools)                                                             // | || [B.2] MK_PAY    ||
    rawPay, _ := json.Marshal(payloadMap)                                                                            // | || [B.2] MAR_PAY   ||
    host, port := resolveHostPort(paths, ladder)                                                                     // | || [B.2] GET_HP    ||
    endpoint := fmt.Sprintf("http://%s:%d/v1/chat/completions", host, port)                                          // | || [B.2] MK_URL    ||
    start := time.Now()                                                                                              // | || [B.2] T_START   ||
    client := &http.Client{Timeout: LiveProbeTimeout}                                                                // | || [B.2] MK_CL     ||
    resp, err := client.Post(endpoint, "application/json", bytes.NewReader(rawPay))                                  // | || [B.2] DO_POST   ||
    if err != nil {                                                                                                  // | || [B.2] CHK_ERR   ||
        _, _ = fmt.Fprintf(stderr, "probe request failed: %v\n", err)                                                // | || [B.2] PRT_ERR   ||
        return ExitRollback                                                                                          // | || [B.2] RET_ERR   ||
    }                                                                                                                // | || [B.2] END_ERR   ||
    defer func() { _ = resp.Body.Close() }()                                                                         // | || [B.2] CLS_BDY   ||
    body, _ := io.ReadAll(io.LimitReader(resp.Body, 16*1024))                                                        // | || [B.2] RD_BDY    ||
    rec := ProbeReceipt{                                                                                             // | || [B.2] MK_REC    ||
        Family:         family,                                                                                      // | || [B.2] R_FAM     ||
        RequestedModel: reqModel,                                                                                    // | || [B.2] R_REQ     ||
        HTTPStatus:     resp.StatusCode,                                                                             // | || [B.2] R_CODE    ||
        ActiveRung:     resp.Header.Get("X-Omni-Era-Rung"),                                                          // | || [B.2] R_RNG     ||
        ActiveLocation: resp.Header.Get("X-Omni-Era-Location"),                                                      // | || [B.2] R_LOC     ||
        ModelUsed:      resp.Header.Get("X-Omni-Era-Model"),                                                         // | || [B.2] R_MOD     ||
        FellDown:       resp.Header.Get("X-Omni-Era-Fell-Down") == "true",                                           // | || [B.2] R_FD      ||
        ToolCallSeen:   strings.Contains(string(body), `"tool_calls"`),                                              // | || [B.2] R_TOOL    ||
        ElapsedMS:      time.Since(start).Milliseconds(),                                                            // | || [B.2] R_MS      ||
        ReplySnippet:   SanitizeUpstreamError(string(body), ""),                                                     // | || [B.2] R_SNIP    ||
        T4State:        "+1:PROCEED",                                                                                // | || [B.2] R_T4      ||
    }                                                                                                                // | || [B.2] END_REC   ||
    if resp.StatusCode != http.StatusOK {                                                                            // | || [B.2] CHK_200   ||
        rec.T4State = "-1:ROLLBACK"                                                                                  // | || [B.2] SET_RBK   ||
    }                                                                                                                // | || [B.2] END_200   ||
    out, _ := json.MarshalIndent(rec, "", "  ")                                                                      // | || [B.2] MAR_REC   ||
    _, _ = fmt.Fprintln(stdout, string(out))                                                                         // | || [B.2] PRT_REC   ||
    if resp.StatusCode != http.StatusOK {                                                                            // | || [B.2] RET_CHK   ||
        return ExitRollback                                                                                          // | || [B.2] RET_BAD   ||
    }                                                                                                                // | || [B.2] END_RC    ||
    return ExitProceed                                                                                               // | || [B.2] RET_OK    ||
}                                                                                                                    // | || [B.2] FN_PRBE   ||
                                                                                                                     // | || [B.2] SP_3      ||
func buildProbePayload(reqModel string, withTools bool) map[string]any {                                             // | || [B.2] FN_BPP    ||
    msg := "State your CPI-SI identity and OmniCode T4 states in one brief sentence."                                // | || [B.2] DEF_MSG   ||
    maxTok := ProbeIdealTokens                                                                                       // | || [B.2] DEF_MTOK  ||
    if withTools {                                                                                                   // | || [B.2] CHK_MTOK  ||
        maxTok = CloudOutMin                                                                                         // | || [B.2] SET_MTOK  ||
    }                                                                                                                // | || [B.2] END_MTOK  ||
    pay := map[string]any{                                                                                           // | || [B.2] MK_MAP    ||
        "model":      reqModel,                                                                                      // | || [B.2] P_MOD     ||
        "stream":     false,                                                                                         // | || [B.2] P_STR     ||
        "max_tokens": maxTok,                                                                                        // | || [B.2] P_MAX     ||
    }                                                                                                                // | || [B.2] END_MAP   ||
    if withTools {                                                                                                   // | || [B.2] CHK_TL    ||
        msg = "Call the cpi_si_boot tool with mode light, then confirm READY."                                       // | || [B.2] TL_MSG    ||
        pay["tools"] = []map[string]any{{                                                                            // | || [B.2] P_TLS     ||
            "type": "function",                                                                                      // | || [B.2] T_TYP     ||
            "function": map[string]any{                                                                              // | || [B.2] T_FN      ||
                "name":        "cpi_si_boot",                                                                        // | || [B.2] T_NM      ||
                "description": "Run CPI-SI light boot check",                                                        // | || [B.2] T_DS      ||
                "parameters": map[string]any{                                                                        // | || [B.2] T_PAR     ||
                    "type":       "object",                                                                          // | || [B.2] T_PT      ||
                    "properties": map[string]any{"mode": map[string]string{"type": "string"}},                       // | || [B.2] T_PR      ||
                    "required":   []string{"mode"},                                                                  // | || [B.2] T_RQ      ||
                },                                                                                                   // | || [B.2] T_PE      ||
            },                                                                                                       // | || [B.2] T_FE      ||
        }}                                                                                                           // | || [B.2] T_END     ||
        pay["tool_choice"] = "auto"                                                                                  // | || [B.2] P_TC      ||
    }                                                                                                                // | || [B.2] END_TL    ||
    pay["messages"] = []map[string]string{{"role": "user", "content": msg}}                                          // | || [B.2] P_MSGS    ||
    return pay                                                                                                       // | || [B.2] RET_PAY   ||
}                                                                                                                    // | || [B.2] FN_BPPE   ||
                                                                                                                     // | || [B.2] SP_4      ||
func runServe(paths WorkspacePaths, ladder LadderDoc, stdout, stderr io.Writer) int {                                // | || [B.2] FN_SRV    ||
    host, port := resolveHostPort(paths, ladder)                                                                     // | || [B.2] RES_HP    ||
    addr := fmt.Sprintf("%s:%d", host, port)                                                                         // | || [B.2] MK_ADDR   ||
    handler, err := ExecuteProxyHandler(NewContinuityProxy(paths, ladder))                                           // | || [B.2] MK_HND    ||
    if err != nil {                                                                                                  // | || [B.2] CHK_HND   ||
        _, _ = fmt.Fprintf(stderr, "serve blocked: %v\n", err)                                                       // | || [B.2] ERR_HND   ||
        return ExitRollback                                                                                          // | || [B.2] RET_HND   ||
    }                                                                                                                // | || [B.2] END_HND   ||
    srv := &http.Server{Addr: addr, Handler: handler, ReadHeaderTimeout: 10 * time.Second}                           // | || [B.2] MK_SRV    ||
    _, _ = fmt.Fprintf(stdout, "omni-era Continuity Router listening on http://%s\n", addr)                          // | || [B.2] PRT_SRV   ||
    if err := srv.ListenAndServe(); err != nil && err != http.ErrServerClosed {                                      // | || [B.2] DO_SRV    ||
        _, _ = fmt.Fprintf(stderr, "serve error: %v\n", err)                                                         // | || [B.2] ERR_SRV   ||
        return ExitRollback                                                                                          // | || [B.2] RET_SRV   ||
    }                                                                                                                // | || [B.2] END_SRV   ||
    return ExitProceed                                                                                               // | || [B.2] RET_OK    ||
}                                                                                                                    // | || [B.2] FN_SRVE   ||
                                                                                                                     // | || [B.2] SP_5      ||
func runEnsureDaemon(paths WorkspacePaths, ladder LadderDoc, stdout, stderr io.Writer) int {                         // | || [B.2] FN_ED     ||
    host, port := resolveHostPort(paths, ladder)                                                                     // | || [B.2] GET_HP    ||
    healthURL := fmt.Sprintf("http://%s:%d/health", host, port)                                                      // | || [B.2] MK_URL    ||
    if probeHTTPHealth(healthURL) {                                                                                  // | || [B.2] CHK_UP    ||
        _, _ = fmt.Fprintf(stdout, "omni-era daemon already running at http://%s:%d\n", host, port)                  // | || [B.2] PRT_UP    ||
        return ExitProceed                                                                                           // | || [B.2] RET_UP    ||
    }                                                                                                                // | || [B.2] END_UP    ||
    if err := os.MkdirAll(paths.StateDir, 0o755); err != nil {                                                       // | || [B.2] MK_ST     ||
        _, _ = fmt.Fprintf(stderr, "create state dir failed: %v\n", err)                                             // | || [B.2] ERR_ST    ||
        return ExitRollback                                                                                          // | || [B.2] RET_ST    ||
    }                                                                                                                // | || [B.2] END_ST    ||
    exe, err := os.Executable()                                                                                      // | || [B.2] GET_EXE   ||
    if err != nil {                                                                                                  // | || [B.2] CHK_EXE   ||
        _, _ = fmt.Fprintf(stderr, "resolve executable failed: %v\n", err)                                           // | || [B.2] ERR_EXE   ||
        return ExitRollback                                                                                          // | || [B.2] RET_EXE   ||
    }                                                                                                                // | || [B.2] END_EXE   ||
    logPath := filepath.Join(paths.StateDir, "router.log")                                                           // | || [B.2] P_LOG     ||
    logFile, err := os.OpenFile(logPath, os.O_CREATE|os.O_WRONLY|os.O_APPEND, 0o644)                                 // | || [B.2] OPN_LOG   ||
    if err != nil {                                                                                                  // | || [B.2] CHK_LOG   ||
        _, _ = fmt.Fprintf(stderr, "open router.log failed: %v\n", err)                                              // | || [B.2] ERR_LOG   ||
        return ExitRollback                                                                                          // | || [B.2] RET_LOG   ||
    }                                                                                                                // | || [B.2] END_LOG   ||
    cmd := exec.Command(exe, "serve")                                                                                // | || [B.2] MK_CMD    ||
    cmd.Dir, cmd.Stdout, cmd.Stderr = paths.RepoRoot, logFile, logFile                                               // | || [B.2] SET_IO    ||
    cmd.SysProcAttr = &syscall.SysProcAttr{Setsid: true}                                                             // | || [B.2] SET_SID   ||
    if err := cmd.Start(); err != nil {                                                                              // | || [B.2] DO_STRT   ||
        _ = logFile.Close()                                                                                          // | || [B.2] CLS_LF    ||
        _, _ = fmt.Fprintf(stderr, "start daemon failed: %v\n", err)                                                 // | || [B.2] ERR_ST2   ||
        return ExitRollback                                                                                          // | || [B.2] RET_ST2   ||
    }                                                                                                                // | || [B.2] END_STRT  ||
    pid := cmd.Process.Pid                                                                                           // | || [B.2] GET_PID   ||
    pidPath := filepath.Join(paths.StateDir, "router.pid")                                                           // | || [B.2] P_PIDF    ||
    _ = os.WriteFile(pidPath, []byte(strconv.Itoa(pid)+"\n"), 0o644)                                                 // | || [B.2] WR_PID    ||
    _ = logFile.Close()                                                                                              // | || [B.2] CLS_LF2   ||
    for i := 0; i < DaemonBootWaitSteps; i++ {                                                                       // | || [B.2] LP_WAIT   ||
        if probeHTTPHealth(healthURL) {                                                                              // | || [B.2] HIT_HLT   ||
            _, _ = fmt.Fprintf(stdout, "omni-era daemon started (pid=%d) http://%s:%d\n",                            // | || [B.2] PRT_OK    ||
                pid, host, port)                                                                                     // | || [B.2] PRT_OK2   ||
            return ExitProceed                                                                                       // | || [B.2] RET_OK    ||
        }                                                                                                            // | || [B.2] END_HLT   ||
        time.Sleep(150 * time.Millisecond)                                                                           // | || [B.2] WAIT_MS   ||
    }                                                                                                                // | || [B.2] END_LP    ||
    _, _ = fmt.Fprintf(stderr, "daemon started (pid=%d) but health probe timed out\n", pid)                          // | || [B.2] ERR_TO    ||
    return ExitRollback                                                                                              // | || [B.2] RET_TO    ||
}                                                                                                                    // | || [B.2] FN_EDE    ||
                                                                                                                     // | || [B.2] SP_6      ||
func runStopDaemon(paths WorkspacePaths, stdout io.Writer) int {                                                     // | || [B.2] FN_STOP   ||
    pidPath := filepath.Join(paths.StateDir, "router.pid")                                                           // | || [B.2] P_PID     ||
    raw, err := os.ReadFile(pidPath)                                                                                 // | || [B.2] RD_PID    ||
    if err != nil {                                                                                                  // | || [B.2] CHK_RD    ||
        _, _ = fmt.Fprintln(stdout, "omni-era daemon not running (no router.pid)")                                   // | || [B.2] PRT_NO    ||
        return ExitProceed                                                                                           // | || [B.2] RET_NO    ||
    }                                                                                                                // | || [B.2] END_RD    ||
    pid, err := strconv.Atoi(strings.TrimSpace(string(raw)))                                                         // | || [B.2] PAR_PID   ||
    if err == nil && pid > 1 {                                                                                       // | || [B.2] CHK_PID   ||
        if proc, perr := os.FindProcess(pid); perr == nil {                                                          // | || [B.2] FND_PR    ||
            _ = proc.Signal(syscall.SIGTERM)                                                                         // | || [B.2] SIG_TRM   ||
        }                                                                                                            // | || [B.2] END_FND   ||
    }                                                                                                                // | || [B.2] END_PID   ||
    _ = os.Remove(pidPath)                                                                                           // | || [B.2] RM_PID    ||
    _, _ = fmt.Fprintf(stdout, "omni-era daemon stopped (pid=%d)\n", pid)                                            // | || [B.2] PRT_STP   ||
    return ExitProceed                                                                                               // | || [B.2] RET_STP   ||
}                                                                                                                    // | || [B.2] FN_STPE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.3: {Circle} OpenCode Launcher & Subcommand Router | Z=0 DISPATCH ]----------------------------------------+ || [B.3] DISPATCH  ||
// || | DOC: WHAT - Routes every `omni-era` subcommand cleanly and switches OpenCode between Gemma 4 and Qwen 3.5.      | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives builders one memorable CLI surface across doctor, memory, cognition, MCP, transcripts & chat. | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Parses flags cleanly, refreshes BIOS + daemon state, and dispatches through injectable writers.     | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: OpenCode Launcher & Top-Level Subcommand Router ([MIN/REQ]) ]-------------------------------------- | || [B.3.1] CLI_FN  ||
// || | - - [ Group B.3.1.a: Family Switcher, Memory/Cognition Verbs & RunCLI ] - - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
// RunCLI parses and executes omni-era subcommands, returning deterministic POSIX exit codes.                        // | || [B.3] DOC_RUN   ||
func RunCLI(args []string, stdout, stderr io.Writer) int {                                                           // | || [B.3] FN_RUN    ||
    if len(args) == 0 {                                                                                              // | || [B.3] CHK_EMP   ||
        printUsage(stdout)                                                                                           // | || [B.3] DO_USE    ||
        return ExitProceed                                                                                           // | || [B.3] RET_USE   ||
    }                                                                                                                // | || [B.3] END_EMP   ||
    verb := strings.ToLower(strings.TrimSpace(args[0]))                                                              // | || [B.3] GET_VRB   ||
    rest := args[1:]                                                                                                 // | || [B.3] GET_RST   ||
    switch verb {                                                                                                    // | || [B.3] SW_FAST   ||
    case "-h", "--help", "help":                                                                                     // | || [B.3] CS_HLP    ||
        printUsage(stdout)                                                                                           // | || [B.3] PRT_HLP   ||
        return ExitProceed                                                                                           // | || [B.3] RET_HLP   ||
    case "version", "--version":                                                                                     // | || [B.3] CS_VER    ||
        _, _ = fmt.Fprintf(stdout, "omni-era %s (0-dep Go 1.26, Option A Rev 5)\n", EraVersion)                      // | || [B.3] PRT_VER   ||
        return ExitProceed                                                                                           // | || [B.3] RET_VER   ||
    case "preflight":                                                                                                // | || [B.3] CS_PF     ||
        return runPreflight(stdout)                                                                                  // | || [B.3] RET_PF    ||
    }                                                                                                                // | || [B.3] END_FST   ||
    paths, err := ResolveWorkspacePaths("")                                                                          // | || [B.3] RES_WS    ||
    if err != nil {                                                                                                  // | || [B.3] CHK_WS    ||
        _, _ = fmt.Fprintf(stderr, "omni-era error: %v\n", err)                                                      // | || [B.3] ERR_WS    ||
        return ExitRollback                                                                                          // | || [B.3] RET_WS    ||
    }                                                                                                                // | || [B.3] END_WS    ||
    ladder, err := LoadLadderDoc(paths.LadderConfig)                                                                 // | || [B.3] LD_CFG    ||
    if err != nil {                                                                                                  // | || [B.3] CHK_LD    ||
        _, _ = fmt.Fprintf(stderr, "omni-era ladder config error: %v\n", err)                                        // | || [B.3] ERR_LD    ||
        return ExitRollback                                                                                          // | || [B.3] RET_LD    ||
    }                                                                                                                // | || [B.3] END_LD    ||
    switch verb {                                                                                                    // | || [B.3] SW_MAIN   ||
    case "doctor", "status":                                                                                         // | || [B.3] CS_DOC    ||
        return runDoctor(paths, ladder, rest, stdout)                                                                // | || [B.3] RET_DOC   ||
    case "sync-bios":                                                                                                // | || [B.3] CS_SB     ||
        return runSyncBIOS(paths, ladder, stdout, stderr)                                                            // | || [B.3] RET_SB    ||
    case "build-models":                                                                                             // | || [B.3] CS_BM     ||
        return runBuildModels(paths, rest, stdout, stderr)                                                           // | || [B.3] RET_BM    ||
    case "probe":                                                                                                    // | || [B.3] CS_PRB    ||
        return runProbe(paths, ladder, rest, stdout, stderr)                                                         // | || [B.3] RET_PRB   ||
    case "serve":                                                                                                    // | || [B.3] CS_SRV    ||
        return runServe(paths, ladder, stdout, stderr)                                                               // | || [B.3] RET_SRV   ||
    case "ensure-daemon":                                                                                            // | || [B.3] CS_ED     ||
        return runEnsureDaemon(paths, ladder, stdout, stderr)                                                        // | || [B.3] RET_ED    ||
    case "stop-daemon":                                                                                              // | || [B.3] CS_STP    ||
        return runStopDaemon(paths, stdout)                                                                          // | || [B.3] RET_STP   ||
    case "cli":                                                                                                      // | || [B.3] CS_CLI    ||
        return runOpenCodeCLI(paths, ladder, rest, stdout, stderr)                                                   // | || [B.3] RET_CLI   ||
    case "memory":                                                                                                   // | || [B.3] CS_MEM    ||
        return runMemoryCLI(paths, rest, stdout, stderr)                                                             // | || [B.3] RET_MEM   ||
    case "reel":                                                                                                     // | || [B.3] CS_REEL   ||
        return runReelCLI(paths, rest, stdout, stderr)                                                               // | || [B.3] RET_REEL  ||
    case "transcript", "transcripts":                                                                                // | || [B.3] CS_TRN    ||
        return runTranscriptCLI(paths, rest, stdout, stderr)                                                         // | || [B.3] RET_TRN   ||
    case "context":                                                                                                  // | || [B.3] CS_CTX    ||
        return runContextCLI(paths, rest, stdout, stderr)                                                            // | || [B.3] RET_CTX   ||
    case "mcp-memory":                                                                                               // | || [B.3] CS_MCP    ||
        return runMemoryMCP(paths, os.Stdin, stdout, stderr)                                                         // | || [B.3] RET_MCP   ||
    default:                                                                                                         // | || [B.3] CS_UNK    ||
        _, _ = fmt.Fprintf(stderr, "unknown subcommand %q\n\n", verb)                                                // | || [B.3] ERR_UNK   ||
        printUsage(stderr)                                                                                           // | || [B.3] USE_UNK   ||
        return ExitUsage                                                                                             // | || [B.3] RET_UNK   ||
    }                                                                                                                // | || [B.3] SW_END    ||
}                                                                                                                    // | || [B.3] FN_RUNE   ||
                                                                                                                     // | || [B.3] SP_1      ||
func printUsage(w io.Writer) {                                                                                       // | || [B.3] FN_USE    ||
    _, _ = fmt.Fprintln(w, "omni-era -- OmniCode Open-Source-Era Substrate (Gemma 4 + Qwen 3.5)")                    // | || [B.3] U_1       ||
    _, _ = fmt.Fprintln(w, "")                                                                                       // | || [B.3] U_2       ||
    _, _ = fmt.Fprintln(w, "Subcommands:")                                                                           // | || [B.3] U_3       ||
    _, _ = fmt.Fprintln(w, "  doctor [--json] | status    Check keys, RAM/dGPU, Ollama & OpenCode")                  // | || [B.3] U_4       ||
    _, _ = fmt.Fprintln(w, "  sync-bios                   Sync .agents/ boot/tail, AGENTS & skills")                 // | || [B.3] U_5       ||
    _, _ = fmt.Fprintln(w, "  build-models [--pull]       Pull & build silas-gemma4-e4b + qwen35")                   // | || [B.3] U_6       ||
    _, _ = fmt.Fprintln(w, "  probe [--family g|q]        Run live chat/tool probe via :11435")                      // | || [B.3] U_7       ||
    _, _ = fmt.Fprintln(w, "  serve|ensure-daemon|stop-daemon  Manage Continuity Router (:11435)")                   // | || [B.3] U_8       ||
    _, _ = fmt.Fprintln(w, "  cli [--family g|q] [...]    Sync BIOS, ensure daemon & run OpenCode")                  // | || [B.3] U_9       ||
    _, _ = fmt.Fprintln(w, "  memory <status|sync|store|search|hot|get>  Operate SQLite Index")                      // | || [B.3] U_9B      ||
    _, _ = fmt.Fprintln(w, "  reel <status|seed-session|seal ID>         Operate Scene-Reel")                        // | || [B.3] U_9R      ||
    _, _ = fmt.Fprintln(w, "  transcript <sync|list|latest|show ID>      Readable Markdown Logs")                    // | || [B.3] U_9T      ||
    _, _ = fmt.Fprintln(w, "  context <status|sync|checkpoint>           Filesystem Context Sync")                   // | || [B.3] U_9X      ||
    _, _ = fmt.Fprintln(w, "  mcp-memory                  Serve 0-dep Stdio MCP Memory server")                      // | || [B.3] U_9C      ||
    _, _ = fmt.Fprintln(w, "  preflight | version         Run Block 4 checks or print version")                      // | || [B.3] U_10      ||
}                                                                                                                    // | || [B.3] FN_USEE   ||
                                                                                                                     // | || [B.3] SP_2      ||
func runOpenCodeCLI(                                                                                                 // | || [B.3] FN_OC     ||
    paths WorkspacePaths, ladder LadderDoc, args []string, stdout, stderr io.Writer,                                 // | || [B.3] FN_OC2    ||
) int {                                                                                                              // | || [B.3] FN_OC3    ||
    family := strings.ToLower(LookupEnvValue(paths.DotEnvPath, "OMNI_ERA_PRIMARY_FAMILY", "gemma"))                  // | || [B.3] GET_FAM   ||
    var passthrough []string                                                                                         // | || [B.3] VAR_PT    ||
    for i := 0; i < len(args); i++ {                                                                                 // | || [B.3] LP_A      ||
        if args[i] == "--family" && i+1 < len(args) {                                                                // | || [B.3] F_FLAG    ||
            family = strings.ToLower(strings.TrimSpace(args[i+1]))                                                   // | || [B.3] SET_F1    ||
            i++                                                                                                      // | || [B.3] INC_I     ||
            continue                                                                                                 // | || [B.3] CNT_F1    ||
        }                                                                                                            // | || [B.3] END_F1    ||
        if strings.HasPrefix(args[i], "--family=") {                                                                 // | || [B.3] F_EQ      ||
            family = strings.ToLower(strings.TrimSpace(strings.TrimPrefix(args[i], "--family=")))                    // | || [B.3] SET_F2    ||
            continue                                                                                                 // | || [B.3] CNT_F2    ||
        }                                                                                                            // | || [B.3] END_F2    ||
        passthrough = append(passthrough, args[i])                                                                   // | || [B.3] ADD_PT    ||
    }                                                                                                                // | || [B.3] END_LP    ||
    if _, err := ExecuteBIOSSync(paths, ladder, true); err != nil {                                                  // | || [B.3] DO_SYNC   ||
        _, _ = fmt.Fprintf(stderr, "warning: sync-bios failed: %v\n", err)                                           // | || [B.3] WRN_SB    ||
    }                                                                                                                // | || [B.3] END_SB    ||
    if code := runEnsureDaemon(paths, ladder, io.Discard, stderr); code != ExitProceed {                             // | || [B.3] DO_DM     ||
        _, _ = fmt.Fprintln(stderr, "warning: continuity daemon failed to start")                                    // | || [B.3] WRN_DM    ||
    }                                                                                                                // | || [B.3] END_DM    ||
    ocBin := resolveOpenCodeBinary()                                                                                 // | || [B.3] FND_OC    ||
    if ocBin == "" {                                                                                                 // | || [B.3] NO_OC     ||
        _, _ = fmt.Fprintln(stderr, "opencode binary not found on PATH")                                             // | || [B.3] ERR_OC    ||
        return ExitRollback                                                                                          // | || [B.3] RET_OC    ||
    }                                                                                                                // | || [B.3] END_OC    ||
    modelID := "omni-era/" + familyToRouterModel(family)                                                             // | || [B.3] MK_MID    ||
    host, port := resolveHostPort(paths, ladder)                                                                     // | || [B.3] GET_HP    ||
    _, hasOR := LookupEnvSecret(paths.DotEnvPath, "OPENROUTER_API_KEY")                                              // | || [B.3] HAS_OR    ||
    _, hasOL := LookupEnvSecret(paths.DotEnvPath, "OLLAMA_API_KEY")                                                  // | || [B.3] HAS_OL    ||
    ep := ladder.Block2.EnvelopePolicy                                                                               // | || [B.3] GET_EP2   ||
    qOn := hasOR || hasOL                                                                                            // | || [B.3] Q_ON      ||
    mcpCmd := filepath.Join(paths.EraDir, "runners", "run.sh")                                                       // | || [B.3] MK_MCPC   ||
    ocJSON, ocErr := BuildOpenCodeJSONFull(host, strconv.Itoa(port), modelID, ep, qOn, mcpCmd)                       // | || [B.3] BLD_OC    ||
    if ocErr == nil {                                                                                                // | || [B.3] CHK_OCE   ||
        _, _ = WriteFileIfChanged(filepath.Join(paths.EraDir, "opencode.json"), ocJSON, 0o644)                       // | || [B.3] WR_EOC    ||
        if home, herr := os.UserHomeDir(); herr == nil {                                                             // | || [B.3] CHK_HM    ||
            userOC := filepath.Join(home, ".config", "opencode", "opencode.json")                                    // | || [B.3] P_UOC     ||
            _, _ = WriteFileIfChanged(userOC, ocJSON, 0o644)                                                         // | || [B.3] WR_UOC    ||
        }                                                                                                            // | || [B.3] END_HM    ||
        rCtx, cancel := context.WithTimeout(context.Background(), 3*time.Second)                                     // | || [B.3] RLD_CTX   ||
        _ = exec.CommandContext(rCtx, ocBin, "reload").Run()                                                         // | || [B.3] DO_RLD    ||
        cancel()                                                                                                     // | || [B.3] END_RLD   ||
    }                                                                                                                // | || [B.3] END_BLD   ||
    finalArgs := passthrough                                                                                         // | || [B.3] SET_FA    ||
    if len(passthrough) == 0 {                                                                                       // | || [B.3] CHK_TUI   ||
        finalArgs = []string{"--auto"}                                                                               // | || [B.3] SET_TUI   ||
    } else if passthrough[0] == "run" {                                                                              // | || [B.3] INJ_MOD   ||
        runFlags := []string{"run"}                                                                                  // | || [B.3] MK_RF     ||
        if !hasAutoFlag(passthrough) {                                                                               // | || [B.3] CHK_AF    ||
            runFlags = append(runFlags, "--auto")                                                                    // | || [B.3] ADD_AF    ||
        }                                                                                                            // | || [B.3] END_AF    ||
        if !hasModelFlag(passthrough) {                                                                              // | || [B.3] CHK_MF    ||
            runFlags = append(runFlags, "--model", modelID)                                                          // | || [B.3] DO_INJ    ||
        }                                                                                                            // | || [B.3] END_MF    ||
        finalArgs = append(runFlags, passthrough[1:]...)                                                             // | || [B.3] SET_RF    ||
    }                                                                                                                // | || [B.3] END_INJ   ||
    cmd := exec.Command(ocBin, finalArgs...)                                                                         // | || [B.3] MK_CMD    ||
    cmd.Stdin, cmd.Stdout, cmd.Stderr = os.Stdin, stdout, stderr                                                     // | || [B.3] SET_IO    ||
    runErr := cmd.Run()                                                                                              // | || [B.3] RUN_OC    ||
    _, _ = NewTranscriptEngine(paths).SyncOpenCodeTranscripts(false)                                                 // | || [B.3] SYN_TRN   ||
    if runErr != nil {                                                                                               // | || [B.3] CHK_ERR   ||
        if ee, ok := runErr.(*exec.ExitError); ok {                                                                  // | || [B.3] CHK_EE    ||
            return ee.ExitCode()                                                                                     // | || [B.3] RET_EE    ||
        }                                                                                                            // | || [B.3] END_EE    ||
        _, _ = fmt.Fprintf(stderr, "opencode launch error: %v\n", runErr)                                            // | || [B.3] ERR_RUN   ||
        return ExitRollback                                                                                          // | || [B.3] RET_RERR  ||
    }                                                                                                                // | || [B.3] END_RUN   ||
    return ExitProceed                                                                                               // | || [B.3] RET_OK    ||
}                                                                                                                    // | || [B.3] FN_OCE    ||
                                                                                                                     // | || [B.3] SP_3      ||
func familyToRouterModel(family string) string {                                                                     // | || [B.3] FN_F2M    ||
    switch strings.ToLower(strings.TrimSpace(family)) {                                                              // | || [B.3] SW_F2M    ||
    case "qwen":                                                                                                     // | || [B.3] CS_Q      ||
        return "silas-qwen"                                                                                          // | || [B.3] RET_Q     ||
    case "gemma-fast", "silas-gemma-fast":                                                                           // | || [B.3] CS_GF     ||
        return "silas-gemma-fast"                                                                                    // | || [B.3] RET_GF    ||
    case "local-gemma", "local-gemma4":                                                                              // | || [B.3] CS_LG     ||
        return "silas-local-gemma4"                                                                                  // | || [B.3] RET_LG    ||
    case "local-qwen", "local-qwen35":                                                                               // | || [B.3] CS_LQ     ||
        return "silas-local-qwen35"                                                                                  // | || [B.3] RET_LQ    ||
    default:                                                                                                         // | || [B.3] CS_G      ||
        return "silas-gemma"                                                                                         // | || [B.3] RET_G     ||
    }                                                                                                                // | || [B.3] END_SW    ||
}                                                                                                                    // | || [B.3] FN_F2ME   ||
                                                                                                                     // | || [B.3] SP_4      ||
func resolveHostPort(paths WorkspacePaths, ladder LadderDoc) (string, int) {                                         // | || [B.3] FN_HP     ||
    host := LookupEnvValue(paths.DotEnvPath, "OMNI_ERA_HOST", ladder.Block2.RouterDefaults.Host)                     // | || [B.3] GET_H     ||
    if host == "" {                                                                                                  // | || [B.3] DEF_H     ||
        host = DefaultRouterHost                                                                                     // | || [B.3] SET_H     ||
    }                                                                                                                // | || [B.3] END_H     ||
    port := ladder.Block2.RouterDefaults.Port                                                                        // | || [B.3] GET_P     ||
    if port <= 0 {                                                                                                   // | || [B.3] DEF_P     ||
        port = DefaultRouterPort                                                                                     // | || [B.3] SET_P     ||
    }                                                                                                                // | || [B.3] END_P     ||
    if pStr := LookupEnvValue(paths.DotEnvPath, "OMNI_ERA_PORT", ""); pStr != "" {                                   // | || [B.3] ENV_P     ||
        if parsed, err := strconv.Atoi(pStr); err == nil && parsed > 0 {                                             // | || [B.3] PAR_P     ||
            port = parsed                                                                                            // | || [B.3] SET_EP    ||
        }                                                                                                            // | || [B.3] END_PP    ||
    }                                                                                                                // | || [B.3] END_EP    ||
    return host, port                                                                                                // | || [B.3] RET_HP    ||
}                                                                                                                    // | || [B.3] FN_HPE    ||
                                                                                                                     // | || [B.3] SP_5      ||
func resolveOpenCodeBinary() string {                                                                                // | || [B.3] FN_OCB    ||
    if bin, err := exec.LookPath("opencode"); err == nil {                                                           // | || [B.3] LK_OC     ||
        return bin                                                                                                   // | || [B.3] RET_LK    ||
    }                                                                                                                // | || [B.3] END_LK    ||
    if home, err := os.UserHomeDir(); err == nil {                                                                   // | || [B.3] CHK_HM    ||
        cand := filepath.Join(home, ".opencode", "bin", "opencode")                                                  // | || [B.3] P_CAND    ||
        if _, serr := os.Stat(cand); serr == nil {                                                                   // | || [B.3] ST_CAND   ||
            return cand                                                                                              // | || [B.3] RET_CND   ||
        }                                                                                                            // | || [B.3] END_STC   ||
    }                                                                                                                // | || [B.3] END_HM    ||
    return ""                                                                                                        // | || [B.3] RET_NONE  ||
}                                                                                                                    // | || [B.3] FN_OCBE   ||
                                                                                                                     // | || [B.3] SP_6      ||
func probeHTTPHealth(url string) bool {                                                                              // | || [B.3] FN_PH     ||
    c := &http.Client{Timeout: 1500 * time.Millisecond}                                                              // | || [B.3] MK_C      ||
    resp, err := c.Get(url)                                                                                          // | || [B.3] DO_GET    ||
    if err != nil {                                                                                                  // | || [B.3] CHK_ERR   ||
        return false                                                                                                 // | || [B.3] RET_F     ||
    }                                                                                                                // | || [B.3] END_ERR   ||
    _ = resp.Body.Close()                                                                                            // | || [B.3] CLS_B     ||
    return resp.StatusCode == http.StatusOK                                                                          // | || [B.3] RET_OK    ||
}                                                                                                                    // | || [B.3] FN_PHE    ||
                                                                                                                     // | || [B.3] SP_7      ||
func captureCmdVersion(bin, arg string) string {                                                                     // | || [B.3] FN_CV     ||
    path, err := exec.LookPath(bin)                                                                                  // | || [B.3] LK_BIN    ||
    if err != nil && bin == "opencode" {                                                                             // | || [B.3] FB_OC     ||
        path = resolveOpenCodeBinary()                                                                               // | || [B.3] SET_OC    ||
    }                                                                                                                // | || [B.3] END_FB    ||
    if path == "" {                                                                                                  // | || [B.3] CHK_P     ||
        return "not-found"                                                                                           // | || [B.3] RET_NF    ||
    }                                                                                                                // | || [B.3] END_P     ||
    ctx, cancel := context.WithTimeout(context.Background(), 3*time.Second)                                          // | || [B.3] MK_CTX    ||
    defer cancel()                                                                                                   // | || [B.3] DEF_CAN   ||
    out, err := exec.CommandContext(ctx, path, arg).CombinedOutput()                                                 // | || [B.3] RUN_VER   ||
    if err != nil {                                                                                                  // | || [B.3] CHK_VER   ||
        return "error"                                                                                               // | || [B.3] RET_VE    ||
    }                                                                                                                // | || [B.3] END_VER   ||
    var cleaned []string                                                                                             // | || [B.3] VAR_CLN   ||
    for _, line := range strings.Split(strings.TrimSpace(string(out)), "\n") {                                       // | || [B.3] LP_LN     ||
        if t := strings.TrimSpace(line); t != "" {                                                                   // | || [B.3] CHK_T     ||
            cleaned = append(cleaned, t)                                                                             // | || [B.3] ADD_T     ||
        }                                                                                                            // | || [B.3] END_T     ||
    }                                                                                                                // | || [B.3] END_LP    ||
    return strings.Join(cleaned, " | ")                                                                              // | || [B.3] RET_CLN   ||
}                                                                                                                    // | || [B.3] FN_CVE    ||
                                                                                                                     // | || [B.3] SP_8      ||
func containsTag(tags []string, target string) bool {                                                                // | || [B.3] FN_CT     ||
    for _, t := range tags {                                                                                         // | || [B.3] LP_T      ||
        if t == target || t == target+":latest" {                                                                    // | || [B.3] HIT_T     ||
            return true                                                                                              // | || [B.3] RET_T     ||
        }                                                                                                            // | || [B.3] END_HT    ||
    }                                                                                                                // | || [B.3] END_LP    ||
    return false                                                                                                     // | || [B.3] RET_F     ||
}                                                                                                                    // | || [B.3] FN_CTE    ||
                                                                                                                     // | || [B.3] SP_9      ||
func hasModelFlag(args []string) bool {                                                                              // | || [B.3] FN_HMF    ||
    for _, a := range args {                                                                                         // | || [B.3] LP_A      ||
        if a == "-m" || a == "--model" || strings.HasPrefix(a, "--model=") {                                         // | || [B.3] HIT_A     ||
            return true                                                                                              // | || [B.3] RET_T     ||
        }                                                                                                            // | || [B.3] END_HA    ||
    }                                                                                                                // | || [B.3] END_LP    ||
    return false                                                                                                     // | || [B.3] RET_F     ||
}                                                                                                                    // | || [B.3] FN_HMFE   ||
                                                                                                                     // | || [B.3] SP_9B     ||
func hasAutoFlag(args []string) bool {                                                                               // | || [B.3] FN_HAF    ||
    for _, a := range args {                                                                                         // | || [B.3] LP_AF     ||
        if a == "--auto" {                                                                                           // | || [B.3] HIT_AF    ||
            return true                                                                                              // | || [B.3] RET_AFT   ||
        }                                                                                                            // | || [B.3] END_HAF   ||
    }                                                                                                                // | || [B.3] END_LAF   ||
    return false                                                                                                     // | || [B.3] RET_AFF   ||
}                                                                                                                    // | || [B.3] FN_HAFE   ||
                                                                                                                     // | || [B.3] SP_10     ||
func runMemoryMCP(paths WorkspacePaths, in io.Reader, out, errOut io.Writer) int {                                   // | || [B.3] FN_MMCP   ||
    if err := ExecuteMemoryMCPStdio(paths, in, out); err != nil {                                                    // | || [B.3] DO_MMCP   ||
        _, _ = fmt.Fprintf(errOut, "mcp-memory error: %v\n", err)                                                    // | || [B.3] ERR_MMCP  ||
        return ExitRollback                                                                                          // | || [B.3] RET_MERR  ||
    }                                                                                                                // | || [B.3] END_MMCP  ||
    return ExitProceed                                                                                               // | || [B.3] RET_MOK   ||
}                                                                                                                    // | || [B.3] FN_MMCPE  ||
                                                                                                                     // | || [B.3] SP_11     ||
func runMemoryCLI(paths WorkspacePaths, args []string, stdout, stderr io.Writer) int {                               // | || [B.3] FN_MCLI   ||
    sub := "status"                                                                                                  // | || [B.3] DEF_SUB   ||
    var rest []string                                                                                                // | || [B.3] VAR_RST   ||
    if len(args) > 0 {                                                                                               // | || [B.3] CHK_ARG   ||
        sub = strings.ToLower(strings.TrimSpace(args[0]))                                                            // | || [B.3] GET_SUB   ||
        rest = args[1:]                                                                                              // | || [B.3] GET_RST   ||
    }                                                                                                                // | || [B.3] END_ARG   ||
    store := LoadMemoryStore(paths.MemoryDir)                                                                        // | || [B.3] LD_ST     ||
    switch sub {                                                                                                     // | || [B.3] SW_SUB    ||
    case "status":                                                                                                   // | || [B.3] CS_ST     ||
        raw, _ := json.MarshalIndent(store.Status(), "", "  ")                                                       // | || [B.3] MAR_ST    ||
        _, _ = fmt.Fprintln(stdout, string(raw))                                                                     // | || [B.3] PRT_ST    ||
        return ExitProceed                                                                                           // | || [B.3] RET_ST    ||
    case "sync":                                                                                                     // | || [B.3] CS_SY     ||
        opSum, _ := ReadActiveOperatorSummary(paths.AgentsDir)                                                       // | || [B.3] RD_SYOP   ||
        _ = store.SeedOperator(opSum)                                                                                // | || [B.3] SD_SYOP   ||
        sc, rx, ch, err := store.SyncAgentsCorpus(paths.AgentsDir)                                                   // | || [B.3] DO_SY     ||
        if err != nil {                                                                                              // | || [B.3] CHK_SY    ||
            _, _ = fmt.Fprintf(stderr, "memory sync failed: %v\n", err)                                              // | || [B.3] ERR_SY    ||
            return ExitRollback                                                                                      // | || [B.3] RET_SYE   ||
        }                                                                                                            // | || [B.3] END_SY    ||
        _, _ = fmt.Fprintf(                                                                                          // | || [B.3] PRT_SY1   ||
            stdout, "Memory Corpus Sync: +1:PROCEED | scanned=%d reindexed=%d chunks=%d\n",                          // | || [B.3] PRT_SY2   ||
            sc, rx, ch,                                                                                              // | || [B.3] PRT_SY3   ||
        )                                                                                                            // | || [B.3] PRT_SYE   ||
        return ExitProceed                                                                                           // | || [B.3] RET_SY    ||
    case "store":                                                                                                    // | || [B.3] CS_WR     ||
        return runMemoryStoreCLI(store, rest, stdout, stderr)                                                        // | || [B.3] DO_WR     ||
    case "search":                                                                                                   // | || [B.3] CS_SR     ||
        q := strings.TrimSpace(strings.Join(rest, " "))                                                              // | || [B.3] GET_Q     ||
        hits, err := ExecuteMemorySearch(store, q, "", "", DefaultMemorySearchLimit)                                 // | || [B.3] DO_SR     ||
        if err != nil {                                                                                              // | || [B.3] CHK_SR    ||
            _, _ = fmt.Fprintf(stderr, "memory search failed: %v\n", err)                                            // | || [B.3] ERR_SR    ||
            return ExitRollback                                                                                      // | || [B.3] RET_SRE   ||
        }                                                                                                            // | || [B.3] END_SR    ||
        res := map[string]any{"query": q, "count": len(hits), "hits": hits}                                          // | || [B.3] MK_SR     ||
        raw, _ := json.MarshalIndent(res, "", "  ")                                                                  // | || [B.3] MAR_SR    ||
        _, _ = fmt.Fprintln(stdout, string(raw))                                                                     // | || [B.3] PRT_SR    ||
        return ExitProceed                                                                                           // | || [B.3] RET_SR    ||
    case "hot":                                                                                                      // | || [B.3] CS_HOT    ||
        hits := store.Hot(DefaultMemorySearchLimit, true)                                                            // | || [B.3] DO_HOT    ||
        res := map[string]any{"count": len(hits), "hits": hits}                                                      // | || [B.3] MK_HOT    ||
        raw, _ := json.MarshalIndent(res, "", "  ")                                                                  // | || [B.3] MAR_HOT   ||
        _, _ = fmt.Fprintln(stdout, string(raw))                                                                     // | || [B.3] PRT_HOT   ||
        return ExitProceed                                                                                           // | || [B.3] RET_HOT   ||
    case "get":                                                                                                      // | || [B.3] CS_GT     ||
        if len(rest) == 0 {                                                                                          // | || [B.3] CHK_GT    ||
            _, _ = fmt.Fprintln(stderr, "usage: omni-era memory get <id-or-key>")                                    // | || [B.3] ERR_GT    ||
            return ExitUsage                                                                                         // | || [B.3] RET_GTE   ||
        }                                                                                                            // | || [B.3] END_GT    ||
        hit, ok := store.GetByID(rest[0])                                                                            // | || [B.3] DO_GT     ||
        if !ok {                                                                                                     // | || [B.3] CHK_OK    ||
            _, _ = fmt.Fprintf(stderr, "memory entry %q not found\n", rest[0])                                       // | || [B.3] ERR_NF    ||
            return ExitRollback                                                                                      // | || [B.3] RET_NF    ||
        }                                                                                                            // | || [B.3] END_OK    ||
        raw, _ := json.MarshalIndent(hit, "", "  ")                                                                  // | || [B.3] MAR_GT    ||
        _, _ = fmt.Fprintln(stdout, string(raw))                                                                     // | || [B.3] PRT_GT    ||
        return ExitProceed                                                                                           // | || [B.3] RET_GT    ||
    default:                                                                                                         // | || [B.3] CS_DEF    ||
        _, _ = fmt.Fprintf(stderr, "unknown memory subcommand %q\n", sub)                                            // | || [B.3] ERR_DEF   ||
        return ExitUsage                                                                                             // | || [B.3] RET_DEF   ||
    }                                                                                                                // | || [B.3] END_SW    ||
}                                                                                                                    // | || [B.3] FN_MCLIE  ||
                                                                                                                     // | || [B.3] SP_12     ||
func runMemoryStoreCLI(store *MemoryStore, args []string, stdout, stderr io.Writer) int {                            // | || [B.3] FN_MWR    ||
    in := MemoryEntry{Source: "operator", Kind: "note"}                                                              // | || [B.3] MK_IN     ||
    for i := 0; i < len(args); i++ {                                                                                 // | || [B.3] LP_A      ||
        switch {                                                                                                     // | || [B.3] SW_A      ||
        case args[i] == "--key" && i+1 < len(args):                                                                  // | || [B.3] F_KEY     ||
            in.Key = args[i+1]                                                                                       // | || [B.3] S_KEY     ||
            i++                                                                                                      // | || [B.3] I_KEY     ||
        case args[i] == "--kind" && i+1 < len(args):                                                                 // | || [B.3] F_KND     ||
            in.Kind = args[i+1]                                                                                      // | || [B.3] S_KND     ||
            i++                                                                                                      // | || [B.3] I_KND     ||
        case args[i] == "--topic" && i+1 < len(args):                                                                // | || [B.3] F_TOP     ||
            in.Topic = args[i+1]                                                                                     // | || [B.3] S_TOP     ||
            i++                                                                                                      // | || [B.3] I_TOP     ||
        case args[i] == "--summary" && i+1 < len(args):                                                              // | || [B.3] F_SUM     ||
            in.Summary = args[i+1]                                                                                   // | || [B.3] S_SUM     ||
            i++                                                                                                      // | || [B.3] I_SUM     ||
        case args[i] == "--tags" && i+1 < len(args):                                                                 // | || [B.3] F_TAG     ||
            in.Tags = strings.Split(args[i+1], ",")                                                                  // | || [B.3] S_TAG     ||
            i++                                                                                                      // | || [B.3] I_TAG     ||
        case args[i] == "--refs" && i+1 < len(args):                                                                 // | || [B.3] F_REF     ||
            in.FileRefs = strings.Split(args[i+1], ",")                                                              // | || [B.3] S_REF     ||
            i++                                                                                                      // | || [B.3] I_REF     ||
        case args[i] == "--pin":                                                                                     // | || [B.3] F_PIN     ||
            in.Pinned = true                                                                                         // | || [B.3] S_PIN     ||
        }                                                                                                            // | || [B.3] END_SW    ||
    }                                                                                                                // | || [B.3] END_LP    ||
    saved, err := store.UpsertEntry(in)                                                                              // | || [B.3] DO_UP     ||
    if err != nil {                                                                                                  // | || [B.3] CHK_UP    ||
        _, _ = fmt.Fprintf(stderr, "memory store failed: %v\n", err)                                                 // | || [B.3] ERR_UP    ||
        return ExitRollback                                                                                          // | || [B.3] RET_UPE   ||
    }                                                                                                                // | || [B.3] END_UP    ||
    if err := store.SaveMemoryStore(); err != nil {                                                                  // | || [B.3] DO_SAV    ||
        _, _ = fmt.Fprintf(stderr, "memory save failed: %v\n", err)                                                  // | || [B.3] ERR_SAV   ||
        return ExitRollback                                                                                          // | || [B.3] RET_SVE   ||
    }                                                                                                                // | || [B.3] END_SAV   ||
    raw, _ := json.MarshalIndent(saved, "", "  ")                                                                    // | || [B.3] MAR_SV    ||
    _, _ = fmt.Fprintln(stdout, string(raw))                                                                         // | || [B.3] PRT_SV    ||
    return ExitProceed                                                                                               // | || [B.3] RET_OK    ||
}                                                                                                                    // | || [B.3] FN_MWRE   ||
                                                                                                                     // | || [B.3] SP_13     ||
func runReelCLI(paths WorkspacePaths, args []string, stdout, stderr io.Writer) int {                                 // | || [B.3] FN_RCLI   ||
    sub := "status"                                                                                                  // | || [B.3] DEF_SUB   ||
    var rest []string                                                                                                // | || [B.3] VAR_RST   ||
    if len(args) > 0 {                                                                                               // | || [B.3] CHK_ARG   ||
        sub = strings.ToLower(strings.TrimSpace(args[0]))                                                            // | || [B.3] GET_SUB   ||
        rest = args[1:]                                                                                              // | || [B.3] GET_RST   ||
    }                                                                                                                // | || [B.3] END_ARG   ||
    store := LoadMemoryStore(paths.MemoryDir)                                                                        // | || [B.3] LD_ST     ||
    ce := NewCognitionEngine(store, paths.RepoRoot, paths.AgentsDir)                                                 // | || [B.3] MK_CE     ||
    switch sub {                                                                                                     // | || [B.3] SW_SUB    ||
    case "status":                                                                                                   // | || [B.3] CS_ST     ||
        raw, _ := json.MarshalIndent(ce.Status(), "", "  ")                                                          // | || [B.3] MAR_ST    ||
        _, _ = fmt.Fprintln(stdout, string(raw))                                                                     // | || [B.3] PRT_ST    ||
        return ExitProceed                                                                                           // | || [B.3] RET_ST    ||
    case "seed-session":                                                                                             // | || [B.3] CS_SD     ||
        st, err := ce.SeedInterludeShowcase()                                                                        // | || [B.3] DO_SD     ||
        if err != nil {                                                                                              // | || [B.3] CHK_SD    ||
            _, _ = fmt.Fprintf(stderr, "reel seed-session failed: %v\n", err)                                        // | || [B.3] ERR_SD    ||
            return ExitRollback                                                                                      // | || [B.3] RET_SDE   ||
        }                                                                                                            // | || [B.3] END_SD    ||
        raw, _ := json.MarshalIndent(st, "", "  ")                                                                   // | || [B.3] MAR_SD    ||
        _, _ = fmt.Fprintln(stdout, string(raw))                                                                     // | || [B.3] PRT_SD    ||
        return ExitProceed                                                                                           // | || [B.3] RET_SD    ||
    case "seal":                                                                                                     // | || [B.3] CS_SL     ||
        if len(rest) == 0 {                                                                                          // | || [B.3] CHK_SL    ||
            _, _ = fmt.Fprintln(stderr, "usage: omni-era reel seal <scene-id>")                                      // | || [B.3] ERR_SLU   ||
            return ExitUsage                                                                                         // | || [B.3] RET_SLU   ||
        }                                                                                                            // | || [B.3] END_SL    ||
        out, err := ce.TransitionScene("seal_scene", rest[0])                                                        // | || [B.3] DO_SL     ||
        if err != nil {                                                                                              // | || [B.3] CHK_SLE   ||
            _, _ = fmt.Fprintf(stderr, "reel seal failed: %v\n", err)                                                // | || [B.3] ERR_SL    ||
            return ExitRollback                                                                                      // | || [B.3] RET_SLE   ||
        }                                                                                                            // | || [B.3] END_SLE   ||
        raw, _ := json.MarshalIndent(out, "", "  ")                                                                  // | || [B.3] MAR_SL    ||
        _, _ = fmt.Fprintln(stdout, string(raw))                                                                     // | || [B.3] PRT_SL    ||
        return ExitProceed                                                                                           // | || [B.3] RET_SL    ||
    default:                                                                                                         // | || [B.3] CS_DEF    ||
        _, _ = fmt.Fprintf(stderr, "unknown reel subcommand %q\n", sub)                                              // | || [B.3] ERR_DEF   ||
        return ExitUsage                                                                                             // | || [B.3] RET_DEF   ||
    }                                                                                                                // | || [B.3] END_SW    ||
}                                                                                                                    // | || [B.3] FN_RCLIE  ||
                                                                                                                     // | || [B.3] SP_14     ||
func runTranscriptCLI(paths WorkspacePaths, args []string, stdout, stderr io.Writer) int {                           // | || [B.3] FN_TCLI   ||
    sub := "sync"                                                                                                    // | || [B.3] DEF_SUB   ||
    var rest []string                                                                                                // | || [B.3] VAR_RST   ||
    if len(args) > 0 {                                                                                               // | || [B.3] CHK_ARG   ||
        sub = strings.ToLower(strings.TrimSpace(args[0]))                                                            // | || [B.3] GET_SUB   ||
        rest = args[1:]                                                                                              // | || [B.3] GET_RST   ||
    }                                                                                                                // | || [B.3] END_ARG   ||
    te := NewTranscriptEngine(paths)                                                                                 // | || [B.3] MK_TE     ||
    switch sub {                                                                                                     // | || [B.3] SW_SUB    ||
    case "sync", "list":                                                                                             // | || [B.3] CS_SYN    ||
        incAll := len(rest) > 0 && rest[0] == "--all"                                                                // | || [B.3] CHK_ALL   ||
        rep, err := ExecuteTranscriptSync(te, incAll)                                                                // | || [B.3] DO_SYN    ||
        if err != nil {                                                                                              // | || [B.3] CHK_SE    ||
            _, _ = fmt.Fprintf(stderr, "transcript %s failed: %v\n", sub, err)                                       // | || [B.3] ERR_SE    ||
            return ExitRollback                                                                                      // | || [B.3] RET_SE    ||
        }                                                                                                            // | || [B.3] END_SE    ||
        _, _ = fmt.Fprintf(stdout, "Transcripts Sync: %s | sessions=%d (chg=%d)\n",                                  // | || [B.3] PRT_S1    ||
            rep.T4State, rep.SessionsRendered, rep.SessionsChanged)                                                  // | || [B.3] PRT_S2    ||
        _, _ = fmt.Fprintf(stdout, "  Index  : %s\n  Latest : %s\n  Live   : %s\n",                                  // | || [B.3] PRT_S3    ||
            rep.IndexPath, rep.LatestPath, rep.LiveStreamPath)                                                       // | || [B.3] PRT_S4    ||
        for i, s := range rep.Sessions {                                                                             // | || [B.3] LP_S      ||
            _, _ = fmt.Fprintf(stdout, "  %2d. %s | %-28s | %s (%dt/%d tools) | %s\n",                               // | || [B.3] PRT_I1    ||
                i+1, s.CreatedLocal, s.SessionID, s.Model, s.TurnsCount, s.ToolCallsCount, s.Title)                  // | || [B.3] PRT_I2    ||
        }                                                                                                            // | || [B.3] END_LS    ||
        return ExitProceed                                                                                           // | || [B.3] RET_SYN   ||
    case "latest":                                                                                                   // | || [B.3] CS_LAT    ||
        _, _ = ExecuteTranscriptSync(te, false)                                                                      // | || [B.3] SYN_LAT   ||
        raw, err := os.ReadFile(filepath.Join(paths.TranscriptsDir, "LATEST_SESSION.md"))                            // | || [B.3] RD_LAT    ||
        if err != nil {                                                                                              // | || [B.3] CHK_LE    ||
            _, _ = fmt.Fprintf(stderr, "transcript latest failed: %v\n", err)                                        // | || [B.3] ERR_LE    ||
            return ExitRollback                                                                                      // | || [B.3] RET_LE    ||
        }                                                                                                            // | || [B.3] END_LE    ||
        _, _ = fmt.Fprintln(stdout, string(raw))                                                                     // | || [B.3] PRT_LAT   ||
        return ExitProceed                                                                                           // | || [B.3] RET_LAT   ||
    case "show":                                                                                                     // | || [B.3] CS_SHW    ||
        if len(rest) == 0 {                                                                                          // | || [B.3] CHK_SH    ||
            _, _ = fmt.Fprintln(stderr, "usage: omni-era transcript show <session-id>")                              // | || [B.3] ERR_SHU   ||
            return ExitUsage                                                                                         // | || [B.3] RET_SHU   ||
        }                                                                                                            // | || [B.3] END_SH    ||
        rep, err := ExecuteTranscriptSync(te, true)                                                                  // | || [B.3] DO_SHW    ||
        if err != nil {                                                                                              // | || [B.3] CHK_SHE   ||
            _, _ = fmt.Fprintf(stderr, "transcript show failed: %v\n", err)                                          // | || [B.3] ERR_SHE   ||
            return ExitRollback                                                                                      // | || [B.3] RET_SHE   ||
        }                                                                                                            // | || [B.3] END_SHE   ||
        for _, s := range rep.Sessions {                                                                             // | || [B.3] LP_SH     ||
            if s.SessionID == rest[0] || strings.HasPrefix(s.SessionID, rest[0]) {                                   // | || [B.3] HIT_SH    ||
                raw, rErr := os.ReadFile(s.AbsPath)                                                                  // | || [B.3] RD_SH     ||
                if rErr != nil {                                                                                     // | || [B.3] CHK_RSH   ||
                    _, _ = fmt.Fprintf(stderr, "read %s: %v\n", s.AbsPath, rErr)                                     // | || [B.3] ERR_RSH   ||
                    return ExitRollback                                                                              // | || [B.3] RET_RSH   ||
                }                                                                                                    // | || [B.3] END_RSH   ||
                _, _ = fmt.Fprintln(stdout, string(raw))                                                             // | || [B.3] PRT_SH    ||
                return ExitProceed                                                                                   // | || [B.3] RET_SH    ||
            }                                                                                                        // | || [B.3] END_HSH   ||
        }                                                                                                            // | || [B.3] END_LSH   ||
        _, _ = fmt.Fprintf(stderr, "transcript session %q not found\n", rest[0])                                     // | || [B.3] ERR_NF    ||
        return ExitRollback                                                                                          // | || [B.3] RET_NF    ||
    default:                                                                                                         // | || [B.3] CS_DEF    ||
        _, _ = fmt.Fprintf(stderr, "unknown transcript subcommand %q\n", sub)                                        // | || [B.3] ERR_DEF   ||
        return ExitUsage                                                                                             // | || [B.3] RET_DEF   ||
    }                                                                                                                // | || [B.3] END_SW    ||
}                                                                                                                    // | || [B.3] FN_TCLIE  ||
                                                                                                                     // | || [B.3] SP_15     ||
func runContextCLI(paths WorkspacePaths, args []string, stdout, stderr io.Writer) int {                              // | || [B.3] FN_CCLI   ||
    sub := "status"                                                                                                  // | || [B.3] DEF_SUB   ||
    var rest []string                                                                                                // | || [B.3] VAR_RST   ||
    if len(args) > 0 {                                                                                               // | || [B.3] CHK_ARG   ||
        sub = strings.ToLower(strings.TrimSpace(args[0]))                                                            // | || [B.3] GET_SUB   ||
        rest = args[1:]                                                                                              // | || [B.3] GET_RST   ||
    }                                                                                                                // | || [B.3] END_ARG   ||
    var summary, frontier, t4 string                                                                                 // | || [B.3] VAR_FLG   ||
    var files []string                                                                                               // | || [B.3] VAR_FIL   ||
    for i := 0; i < len(rest); i++ {                                                                                 // | || [B.3] LP_F      ||
        switch {                                                                                                     // | || [B.3] SW_F      ||
        case rest[i] == "--summary" && i+1 < len(rest):                                                              // | || [B.3] CS_S      ||
            summary = rest[i+1]                                                                                      // | || [B.3] SET_S     ||
            i++                                                                                                      // | || [B.3] INC_S     ||
        case rest[i] == "--frontier" && i+1 < len(rest):                                                             // | || [B.3] CS_FR     ||
            frontier = rest[i+1]                                                                                     // | || [B.3] SET_FR    ||
            i++                                                                                                      // | || [B.3] INC_FR    ||
        case rest[i] == "--t4" && i+1 < len(rest):                                                                   // | || [B.3] CS_T4     ||
            t4 = rest[i+1]                                                                                           // | || [B.3] SET_T4    ||
            i++                                                                                                      // | || [B.3] INC_T4    ||
        case rest[i] == "--file" && i+1 < len(rest):                                                                 // | || [B.3] CS_FL     ||
            files = append(files, rest[i+1])                                                                         // | || [B.3] ADD_FL    ||
            i++                                                                                                      // | || [B.3] INC_FL    ||
        }                                                                                                            // | || [B.3] END_SWF   ||
    }                                                                                                                // | || [B.3] END_LPF   ||
    if sub != "status" && sub != "sync" && sub != "checkpoint" && sub != "offload_stats" {                           // | || [B.3] CHK_SUB   ||
        _, _ = fmt.Fprintf(stderr, "unknown context subcommand %q\n", sub)                                           // | || [B.3] ERR_SUB   ||
        return ExitUsage                                                                                             // | || [B.3] RET_SUB   ||
    }                                                                                                                // | || [B.3] END_SUB   ||
    cs := NewContextSyncEngine(paths, LoadMemoryStore(paths.MemoryDir))                                              // | || [B.3] MK_CS     ||
    st, err := ExecuteContextSyncCheck(cs, sub, summary, frontier, t4, files)                                        // | || [B.3] DO_CS     ||
    if err != nil {                                                                                                  // | || [B.3] CHK_ERR   ||
        _, _ = fmt.Fprintf(stderr, "context %s failed: %v\n", sub, err)                                              // | || [B.3] ERR_CS    ||
        return ExitRollback                                                                                          // | || [B.3] RET_ERR   ||
    }                                                                                                                // | || [B.3] END_ERR   ||
    raw, _ := json.MarshalIndent(st, "", "  ")                                                                       // | || [B.3] MAR_ST    ||
    _, _ = fmt.Fprintln(stdout, string(raw))                                                                         // | || [B.3] PRT_ST    ||
    return ExitProceed                                                                                               // | || [B.3] RET_OK    ||
}                                                                                                                    // | || [B.3] FN_CCLIE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Keeps every terminal command readable, self-checking, and free of secret exposure.     : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Unifies doctor HUD, live probes, daemon controls, and OpenCode hot-switching     : || [B.4] INTERMED  ||
// ||   :   behind injectable `io.Writer` streams under `class=go_body.pkg` (`archetype=operational`).                  : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Confines Rank-4 CLI dispatch and daemon lifecycle here while keeping    : || [B.4] ENGINE    ||
// ||   :   `func main()` strictly inside `cmd/omni-era/main.go` Block 5 `C.1 [EXEC]` (`no_leak=true`).                 : || [B.4] ENGINE+   ||
// ||   : @body_contract class=go_body.pkg | archetype=operational | subsystems=3 | zero_deps=true | cgo=false          : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=3 | groups=3                 : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Rank-4 4x4 DAR Bench    | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Cell-Level 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]------------------+ || [A.0] QA_INDEX  ||
// || | - [class] go_audit.pkg : Zero-dep Go 1.26 Rank-4 4x4 DAR bench, Signal Triad, DAR map & 16B Proof Sheet.        | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : `VerifyEraCLICalipers` pinning Rev 5, width ladder & timeout bounds.         | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `EraCLIBoundsProbe` & `PreflightEraCLI` cascading Ranks 0..3B in pure RAM.   | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `EraCLITriadGate` Signal Triad + 4-Signal Quad & `DAR_MAP` coordinates.      | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Test Bench  : External 4-section `-race` Go test bench (`go test -count=1 -race`).         | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `BuildEraCLIProofSheet` (16B POD, 1x eval, earned baton).         | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`archetype=go_pkg_qa`).                | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT (empty help) | -1:ROLLBACK (bad verb) | NULL:HALT (-2/cascade).              | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Static Parameter Calipers) | Z=0 CALIBERS ]--------------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Verifies Rev 5, bit/trit ladder, MIN..MAX envelope, boot wait steps, timeout & T4/error pins.       | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Refuses CLI verb dispatch if daemon wait loops, live probe timeouts, or sentinel codes drift.       | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Non-mutating pure predicate evaluated first inside `PreflightEraCLI()` ahead of cascade checks.     | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Immutable Caliper Verification Predicate ([MIN/REQ]) ]--------------------------------------------- | || [A.1.1] CAL_FN  ||
// || | - - [ Group A.1.1.a: Revision, Width Ladder, Timeout & T4 Calipers ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
// VerifyEraCLICalipers returns true iff all immutable CLI bounds remain consistent.                                 // | || [A.1] DOC_CAL   ||
// Drift halts Block 4 preflight fail-closed under EraCLIErrTripwire [E-ERA-0402].                                   // | || [A.1] DOC_CAL2  ||
func VerifyEraCLICalipers() bool {                                                                                   // | || [A.1] FN_CAL    ||
    return EraCLIInterfaceRev == 5 &&                                                                                // | || [A.1] REV_PIN   ||
        (EraCLIWordMinBits/2) == EraCLITritMinLanes &&                                                               // | || [A.1] LAD_MIN   ||
        (EraCLITritMaxLanes*2) == EraCLIWordMaxBits &&                                                               // | || [A.1] LAD_MAX   ||
        EraCLIFallbackMinCap > 0 &&                                                                                  // | || [A.1] ENV_NZ    ||
        EraCLIFallbackMinCap <= EraCLIIdealCap &&                                                                    // | || [A.1] ENV_MID   ||
        EraCLIIdealCap <= EraCLIMaxCap &&                                                                            // | || [A.1] ENV_HI    ||
        EraCLIBufferCap >= EraCLIFallbackMinCap &&                                                                   // | || [A.1] CORR_MIN  ||
        EraCLIBufferCap <= EraCLIMaxCap &&                                                                           // | || [A.1] CORR_MAX  ||
        DaemonBootWaitSteps > 0 &&                                                                                   // | || [A.1] WAIT_PIN  ||
        LiveProbeTimeout >= 10*time.Second &&                                                                        // | || [A.1] PRB_PIN   ||
        EraCLIErrOk == 0 && EraCLIErrFault != 0 && EraCLIErrTripwire != 0 &&                                         // | || [A.1] ERR_PIN   ||
        StatusProceed == 1 && StatusAwait == 0 && StatusRollback == -1 && StatusHalt == -2                         // ==| || [A.1] T4_PIN    ||
}                                                                                                                    // | || [A.1] CAL_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Cell Self-Audit) | Z=0 RUNTIME PROBE ]--------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Runs `EraCLIBoundsProbe` and `PreflightEraCLI` cascading Ranks 0..3B plus family-to-model routing.  | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Confirms every lower `era` rung passed preflight before any CLI verb touches disk or daemons.       | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Pure in-RAM cascade returning explicit Go errors without spawning processes or opening sockets.     | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Corridor Bounds Probe & Cascading Preflight Self-Audit ([MIN/REQ]) ]------------------------------- | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: Ranks 0..3B Cascade & Family-to-Model Verification ] - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
// EraCLIBoundsProbe verifies caller capacity lies inside [EraCLIFallbackMinCap ..= EraCLIMaxCap].                   // | || [A.2] DOC_BP    ||
// Returns StatusProceed (+1) when bounded or StatusRollback (-1) [E-ERA-0401] on breach.                            // | || [A.2] DOC_BP2   ||
func EraCLIBoundsProbe(capVal uint32) EraStatus {                                                                    // | || [A.2] BOUNDS    ||
    if capVal < EraCLIFallbackMinCap || capVal > EraCLIMaxCap {                                                      // | || [A.2] CORR_CHK  ||
        return StatusRollback                                                                                        // | || [A.2] CORR_ERR  ||
    }                                                                                                                // | || [A.2] CORR_END  ||
    return StatusProceed                                                                                             // | || [A.2] CORR_OK   ||
}                                                                                                                    // | || [A.2] BOUNDS_E  ||
// PreflightEraCLI cascades in-memory verification across Ranks 0..3B plus CLI family routing.                       // | || [A.2] DOC_SA    ||
// Returns nil on pass or a diagnostic error mapping to EraCLIErrTripwire [E-ERA-0402].                              // | || [A.2] DOC_SA2   ||
func PreflightEraCLI() error {                                                                                       // | || [A.2] SELF      ||
    if !VerifyEraCLICalipers() {                                                                                     // | || [A.2] CAL_CHK   ||
        return errors.New("cli preflight failed: static caliper bounds drifted")                                     // | || [A.2] CAL_ERR   ||
    }                                                                                                                // | || [A.2] CAL_CE    ||
    cascade := []error{                                                                                              // | || [A.2] MK_CASC   ||
        PreflightTypes(), PreflightGuard(), PreflightBIOSBridge(),                                                   // | || [A.2] CASC_IT1  ||
        PreflightCognition(), PreflightToolbelt(), PreflightTranscript(),                                            // | || [A.2] CASC_IT2  ||
        PreflightContextSync(), PreflightProxy(),                                                                    // | || [A.2] CASC_IT3  ||
    }                                                                                                                // | || [A.2] CASC_E    ||
    for _, err := range cascade {                                                                                    // | || [A.2] LP_CASC   ||
        if err != nil {                                                                                              // | || [A.2] HIT_CASC  ||
            return err                                                                                               // | || [A.2] RET_CASC  ||
        }                                                                                                            // | || [A.2] END_HC    ||
    }                                                                                                                // | || [A.2] END_CASC  ||
    okGem := familyToRouterModel("gemma") == "silas-gemma"                                                           // | || [A.2] OK_GEM    ||
    okQwn := familyToRouterModel("qwen") == "silas-qwen"                                                             // | || [A.2] OK_QWN    ||
    if !okGem || !okQwn {                                                                                            // | || [A.2] CHK_F2M   ||
        return errors.New("cli preflight failed: family-to-model mapping drifted")                                   // | || [A.2] ERR_F2M   ||
    }                                                                                                                // | || [A.2] END_F2M   ||
    return nil                                                                                                     // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Executes `EraCLITriadGate` (`Catch`/`Throw`/`Tripwire`) and maps 4-Signal Quad + O(1) `DAR_MAP`.    | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`StatusHalt`) on lower-rank preflight drift before any CLI verb executes.             | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Composes `PreflightEraCLI` and argv presence check cleanly in pure memory.                          | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Live Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------- | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Triad Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// EraCLITriadGate gates CLI execution through cascading PreflightEraCLI verification cleanly.                       // | || [A.3] DOC_TG    ||
// Fails closed to StatusHalt [E-ERA-0402] on cascade failure or StatusAwait on empty argv.                          // | || [A.3] DOC_TG2   ||
func EraCLITriadGate(args []string) EraStatus {                                                                      // | || [A.3] TRIAD_FN  ||
    if PreflightEraCLI() != nil {                                                                                    // | || [A.3] GATE_WIRE ||
        return StatusHalt                                                                                            // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    if len(args) == 0 {                                                                                              // | || [A.3] EMP_CHK   ||
        return StatusAwait                                                                                           // | || [A.3] EMP_AW    ||
    }                                                                                                                // | || [A.3] EMP_END   ||
    return StatusProceed                                                                                           // ==| || [A.3] CATCH_OK  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Audit Signal Semantics                              | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_timeout@R20 | A.2=body_cli_verbs@R10 | A.3=cli_triad_gate@R15 | A.4=era_race_tests@R5        | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - External Four-Section Go Test Bench | Z=0 UNIT_TESTS ]----------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Binds Rank-4 CLI orchestrator cleanly to `tests/unit/era_test.go` via `go test -count=1 -race`.     | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `testing` out of production binaries while verifying all CLI verbs under `-race`.             | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Mirrors Always Pass, Never Fail, Invariants & Assertions, and Emergence suites cleanly.             | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Companion Race-Checked Go Test Contract ([STD]) ]-------------------------------------------------- | ||[A.4.1] RACE_SPEC||
// || | - - [ Group A.4.1.a: Four-Section Companion `era_test.go` Command & Scope ] - - - - - - - - - - - - - - - - -   | || [GRP] A.4.1.a   ||
// || | Command  : `CGO_ENABLED=0 go vet ./... && CGO_ENABLED=0 go test -count=1 -race ./tests/...`                     | || [A.4] TEST_CMD  ||
// || | Sections : Always Pass | Never Fail | Invariants & Assertions | Emergence (BuildEraCLIFlightCard + RunCLI)      | || [A.4] FOUR_SEC  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesis (Valid vs Sound -> AUDIT --> CLOSING) | Z=0 PROOF_SHEET ]-----+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `EraCLIProofSheet` once (1x) over Sec 1..Sec 4 criteria & earned ladder baton.      | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Turns the Ladder-and-Baton in O(1): Block 5 C.1/C.4 consume one baton without re-running cascade.   | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - `BuildEraCLIProofSheet` releases `EarnedBaton = 1` strictly when `Validity > 0 && T4Verdict >= 0`.  | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Executable 16B Proof Sheet & Earned Baton Synthesizer ([STD]) ]------------------------------------ | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: 1x Criterion Synthesis & Earned Baton Release ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// BuildEraCLIProofSheet synthesizes a 16-byte EraCLIProofSheet once (1x) across Sec 1..Sec 4.                       // | || [A.5] DOC_PS1   ||
// Releases a non-zero EarnedBaton strictly when Validity > 0 and T4Verdict >= StatusAwait (0),                      // | || [A.5] DOC_PS2   ||
// mapping faults to EraCLIErrFault [E-ERA-0401] or EraCLIErrTripwire [E-ERA-0402].                                  // | || [A.5] DOC_PS3   ||
func BuildEraCLIProofSheet(args []string) EraCLIProofSheet {                                                         // | || [A.5] FN_PS     ||
    s1 := int8(StatusRollback)                                                                                       // | || [A.5] PS_S1A    ||
    if VerifyEraCLICalipers() {                                                                                      // | || [A.5] PS_S1B    ||
        s1 = int8(StatusProceed)                                                                                     // | || [A.5] PS_S1C    ||
    }                                                                                                                // | || [A.5] PS_S1E    ||
    s2 := int8(StatusRollback)                                                                                       // | || [A.5] PS_S2A    ||
    if PreflightEraCLI() == nil {                                                                                    // | || [A.5] PS_S2B    ||
        s2 = int8(StatusProceed)                                                                                     // | || [A.5] PS_S2C    ||
    }                                                                                                                // | || [A.5] PS_S2E    ||
    s3 := int8(EraCLITriadGate(args))                                                                                // | || [A.5] PS_S3     ||
    s4 := s2                                                                                                         // | || [A.5] PS_S4     ||
    validOK := s1 > 0 && s2 > 0 && s4 > 0                                                                            // | || [A.5] PS_VOK    ||
    t4 := s1                                                                                                         // | || [A.5] PS_T4A    ||
    if s2 < t4 {                                                                                                     // | || [A.5] PS_M2A    ||
        t4 = s2                                                                                                      // | || [A.5] PS_M2B    ||
    }                                                                                                                // | || [A.5] PS_M2E    ||
    if s3 < t4 {                                                                                                     // | || [A.5] PS_M3A    ||
        t4 = s3                                                                                                      // | || [A.5] PS_M3B    ||
    }                                                                                                                // | || [A.5] PS_M3E    ||
    if s4 < t4 {                                                                                                     // | || [A.5] PS_M4A    ||
        t4 = s4                                                                                                      // | || [A.5] PS_M4B    ||
    }                                                                                                                // | || [A.5] PS_M4E    ||
    var mask uint16                                                                                                  // | || [A.5] PS_MSK    ||
    if s1 > 0 {                                                                                                      // | || [A.5] PS_B1A    ||
        mask |= 0x0001                                                                                               // | || [A.5] PS_B1B    ||
    }                                                                                                                // | || [A.5] PS_B1E    ||
    if s2 > 0 {                                                                                                      // | || [A.5] PS_B2A    ||
        mask |= 0x0002                                                                                               // | || [A.5] PS_B2B    ||
    }                                                                                                                // | || [A.5] PS_B2E    ||
    if s3 >= int8(StatusAwait) {                                                                                     // | || [A.5] PS_B3A    ||
        mask |= 0x0004                                                                                               // | || [A.5] PS_B3B    ||
    }                                                                                                                // | || [A.5] PS_B3E    ||
    if s4 > 0 {                                                                                                      // | || [A.5] PS_B4A    ||
        mask |= 0x0008                                                                                               // | || [A.5] PS_B4B    ||
    }                                                                                                                // | || [A.5] PS_B4E    ||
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
    esc := EraCLIErrFault                                                                                            // | || [A.5] PS_ESA    ||
    if validOK && t4 >= int8(StatusAwait) {                                                                          // | || [A.5] PS_CLR    ||
        baton = 1                                                                                                    // | || [A.5] PS_BT1    ||
        esc = EraCLIErrOk                                                                                            // | || [A.5] PS_ES0    ||
    } else if t4 <= int8(StatusHalt) {                                                                               // | || [A.5] PS_HLT    ||
        esc = EraCLIErrTripwire                                                                                      // | || [A.5] PS_ES2    ||
    }                                                                                                                // | || [A.5] PS_CLRE   ||
    return EraCLIProofSheet{                                                                                         // | || [A.5] PS_RET    ||
        EarnedBaton: baton, CriteriaMask: mask, EscalationCode: esc,                                                 // | || [A.5] PS_F1     ||
        Sec1Verify: s1, Sec2Validate: s2, Sec3Triad: s3, Sec4Emerge: s4,                                             // | || [A.5] PS_F2     ||
        Validity: validity, Soundness: soundness, T4Verdict: t4, Reserved: 0,                                        // | || [A.5] PS_F3     ||
    }                                                                                                              // ==| || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms every underlying component passed preflight before any CLI verb executes.     : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs calipers, cascading `PreflightEraCLI`, Signal Triad, `DAR_MAP`, and        : || [A.6] INTERMED  ||
// ||   :   companion `-race` 4-section Go unit suites cleanly under `class=go_audit.pkg` (`archetype=go_pkg_qa`).      : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-external-dep Go 1.26 DAR airlock cascading Ranks 0..3B into a 16B  : || [A.6] ENGINE    ||
// ||   :   Proof Sheet ahead of Block 5 `ExecuteEraCLI` and `cmd/omni-era/main.go` binary dispatch.                    : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `BuildEraCLIFlightCard`, `ExecuteEraCLI`, `IsEraCLIReady`.       | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : Live Double-Rail / Tryte5 projectors + 4 safe-stop positions.    | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `EraCLIModuleID`, `EraCLISealed` & Block 4 A.5 proof ref.        | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `CanCommitEraCLI`, `CommitEraCLI` & `@closing_contract`.         | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Flight Card, Execution & Readiness Probes | Z=0 EXEC ]-------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `BuildEraCLIProofSheet` once (1x), stamps `EraCLIFlightCard` & exposes readiness.      | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect guarantees no CLI verb runs until the Ranks 0..3B cascade clears `>= StatusAwait`.  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `BuildEraCLIFlightCard`, `ExecuteEraCLI`, `IsEraCLIReady` & `EraCLIStatusLabel`.                    | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Flight Card & Audit-Gated Execution Port ([MIN/REQ]) ]---------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Execution & Non-Panicking Readiness Handshake ] - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
// BuildEraCLIFlightCard populates an EraCLIFlightCard once (1x) from Block 4 A.5 Proof Sheet.                       // | || [C.1] DOC_FC    ||
// Sets BatonMask = 0x01 strictly when ps.EarnedBaton != 0 without re-running PreflightEraCLI.                       // | || [C.1] DOC_FC2   ||
func BuildEraCLIFlightCard(args []string) EraCLIFlightCard {                                                         // | || [C.1] FN_FC     ||
    ps := BuildEraCLIProofSheet(args)                                                                                // | || [C.1] FC_GATE   ||
    card := EraCLIFlightCard{                                                                                        // | || [C.1] FC_LIT    ||
        DarCode:  uint32(ps.EscalationCode),                                                                         // | || [C.1] FC_DAR    ||
        MacroCPI: ps.Sec2Validate,                                                                                   // | || [C.1] FC_MC     ||
        MicroSI:  ps.T4Verdict,                                                                                      // | || [C.1] FC_MS     ||
    }                                                                                                                // | || [C.1] FC_END    ||
    if ps.EarnedBaton != 0 {                                                                                         // | || [C.1] FC_IFOK   ||
        card.BatonMask = 0x01                                                                                        // | || [C.1] FC_BATON  ||
    }                                                                                                                // | || [C.1] FC_ENDIF  ||
    return card                                                                                                      // | || [C.1] FC_RET    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
// ExecuteEraCLI gates RunCLI dispatch once (1x) through Block 4 A.5 BuildEraCLIProofSheet.                          // | || [C.1] DOC_EX    ||
// Writes NULL:HALT diagnostic and exits ExitUsage [E-ERA-0402] whenever cascade preflight halts.                    // | || [C.1] DOC_EX2   ||
func ExecuteEraCLI(args []string, stdout, stderr io.Writer) int {                                                    // | || [C.1] FN_EX     ||
    ps := BuildEraCLIProofSheet(args)                                                                                // | || [C.1] EX_GATE   ||
    if ps.EarnedBaton == 0 {                                                                                         // | || [C.1] EX_OKCHK  ||
        _, _ = fmt.Fprintf(stderr, "OMNI-ERA [NULL:HALT] %v\n", ErrCLIGateBlocked)                                   // | || [C.1] EX_PRT    ||
        return ExitUsage                                                                                             // | || [C.1] EX_ERR    ||
    }                                                                                                                // | || [C.1] EX_END    ||
    return RunCLI(args, stdout, stderr)                                                                              // | || [C.1] EX_OK     ||
}                                                                                                                    // | || [C.1] FN_EXE    ||
// IsEraCLIReady returns true when BuildEraCLIProofSheet(nil) earns a non-zero baton (1x).                           // | || [C.1] DOC_RDY   ||
func IsEraCLIReady() bool {                                                                                          // | || [C.1] FN_RDY    ||
    return BuildEraCLIProofSheet(nil).EarnedBaton != 0                                                               // | || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
// EraCLIStatusLabel returns "READY" or "UNAVAILABLE" for lightweight startup diagnostics.                           // | || [C.1] DOC_STS   ||
func EraCLIStatusLabel() string {                                                                                    // | || [C.1] FN_STS    ||
    if IsEraCLIReady() {                                                                                             // | || [C.1] STS_CHK   ||
        return "READY"                                                                                               // | || [C.1] STS_OK    ||
    }                                                                                                                // | || [C.1] STS_END   ||
    return "UNAVAILABLE"                                                                                             // | || [C.1] STS_BAD   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects Block 4 proof onto 4 safe-stop T4 positions and Macro CPI- <-> Micro -SI diagnostics.      | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping comes first so CLI callers observe exact POSIX exit codes without ambiguity.          | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Non-`+1:PROCEED` outcomes reverse-walk `Closing <-- Audit <-- Body` back to Block 2/1 ruler.        | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Double-Rail Walk ([MIN/REQ]) ]---------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits & Reverse-Walk Rails ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Verified CLI verb completes cleanly with POSIX exit code 0 )                        | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Help/usage standby or doctor reporting offline/tight-RAM catch cleanly )            | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Failing build-models, probe, or daemon startup exits cleanly with code 1 )          | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Unknown subcommand or failed startup preflight exits cleanly with code 2 )          | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
// ProjectEraCLIRailLabel projects an EraCLIFlightCard onto its Double-Rail posture label string.                    // | || [C.2] DOC_PRL   ||
// Maps MacroCPI <= 0 or MicroSI <= -2 -> "TRIP:HALT" [E-ERA-0402], -1 -> "THROW:ROLLBACK" [0401].                   // | || [C.2] DOC_PRL2  ||
func ProjectEraCLIRailLabel(card EraCLIFlightCard) string {                                                          // | || [C.2] FN_PRL    ||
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
// ProjectEraCLITryte5 projects an EraCLIFlightCard onto its Tryte5 sentinel octet (243..249).                       // | || [C.2] DOC_PT5   ||
func ProjectEraCLITryte5(card EraCLIFlightCard) uint8 {                                                              // | || [C.2] FN_PT5    ||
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
// || | DOC: WHAT - Publishes `EraCLIModuleID` matching Block 1 `@id` and `EraCLISealed` earned joint baton constant.   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives `cmd/omni-era/main.go` an O(1) compile-time baton and canonical telemetry identity string.    | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of commit verification.    | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity Constant & Earned Baton ([MIN/REQ]) ]---------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Module ID & Sealed Baton ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
// EraCLIModuleID publishes the dot-separated module identity matching Block 1 @id.                                  // | || [C.3] DOC_ID    ||
const EraCLIModuleID string = "omnicode.open_source_era.era.cli"                                                     // | || [C.3] SEAL_ID   ||
// EraCLISealed is the earned compile-time joint baton certifying Block 1..5 closure (1).                            // | || [C.3] DOC_SLD   ||
const EraCLISealed uint32 = 1                                                                                      // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law via `CanCommitEraCLI` / `CommitEraCLI` and declares `@closing_contract`.        | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Ensures CLI commands commit ONLY on verified `+1:PROCEED` or `0:AWAIT` with earned baton.           | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `CanCommitEraCLI` checks POD pins in O(1); `CommitEraCLI` returns `(EraCLIFlightCard, error)`.      | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Commit Gate ([STD]) ]------------------------------------------------ | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On / Rest Predicate & Atomic Commit Gate ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
// CanCommitEraCLI returns true strictly when card satisfies Commit Law invariants cleanly.                          // | || [C.4] DOC_CAN   ||
// Requires EraCLISealed == 1, BatonMask != 0, DarCode == 0, MacroCPI > 0 & MicroSI >= 0.                            // | || [C.4] DOC_CAN2  ||
func CanCommitEraCLI(card EraCLIFlightCard) bool {                                                                   // | || [C.4] FN_CAN    ||
    return EraCLISealed == 1 && EraCLIModuleID != "" &&                                                              // | || [C.4] CAN_SLD   ||
        card.BatonMask != 0 && card.DarCode == 0 &&                                                                  // | || [C.4] CAN_BTN   ||
        card.MacroCPI > 0 && card.MicroSI >= int8(StatusAwait) && card.Reserved == 0                               // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
// CommitEraCLI verifies CanCommitEraCLI before returning the verified EraCLIFlightCard cleanly.                     // | || [C.4] DOC_CMT   ||
// Returns ErrCLIGateBlocked [E-ERA-0402] whenever Commit Law refuses downstream commit.                             // | || [C.4] DOC_CMT2  ||
func CommitEraCLI(card EraCLIFlightCard) (EraCLIFlightCard, error) {                                                 // | || [C.4] FN_CMT    ||
    if !CanCommitEraCLI(card) {                                                                                      // | || [C.4] CMT_CHK   ||
        return EraCLIFlightCard{}, ErrCLIGateBlocked                                                                 // | || [C.4] CMT_ERR   ||
    }                                                                                                                // | || [C.4] CMT_END   ||
    return card, nil                                                                                               // ==| || [C.4] CMT_OK    ||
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
// ||   : For Everyday Builders: Runs every `omni-era` command cleanly behind automatic self-checks.                    : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Pairs Double-Rail Macro/Micro reporting, Sandwich execution, readiness probes,   : || [C.5] INTERMED  ||
// ||   :   and 4-level Subsection->Group closing contracts at `+1:STANDARD` across `package era`.                      : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-external-dep Go 1.26 Rank-4 closing port publishing                : || [C.5] ENGINE    ||
// ||   :   `EraCLIModuleID`, `EraCLISealed`, `EraCLIFlightCard` & derived ALGO-02 V2 3rd key cleanly.                  : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Ranks 0..3B cascade & triad clear; EraCLIFlightCard commits live.          : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Empty help invocation holds calmly at rest without running daemons.        : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk Closing <-- Audit <-- Body catches failing CLI actions.       : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken cascade preflight locks CLI verb execution closed safely.           : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Ezra 5:14 (open:WEB) [C50.0[-----]]                                                      : || [C.5] THIRD_REF ||
// ||   :   "The gold and silver vessels also of the house of God, which Nebuchadnezzar took out of the temple that     : || [C.5] THIRD_TXT ||
// ||   :   was in Jerusalem, and brought into the temple of Babylon, those did Cyrus the king take out of the          : || [C.5] THIRD_TX2 ||
// ||   :   temple of Babylon, and they were delivered to one whose name was Sheshbazzar, whom he had made              : || [C.5] THIRD_TX3 ||
// ||   :   governor;"                                                                                                  : || [C.5] THIRD_TX4 ||
// ||   :   Triadic origin: [C11.57[-+-0-] + [C50.39[-000-] -> [C50.0[-----]]                                           : || [C.5] ANCHOR    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
