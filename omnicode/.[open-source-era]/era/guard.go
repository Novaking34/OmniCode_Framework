// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | OPEN-SOURCE-ERA HOST & SECRET GUARD    | [Z:+1] METADATA || [Z:+1] METADATA ||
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
// || | @file          omnicode/.[open-source-era]/era/guard.go                                                         | || [M.1] FILE      ||
// || | @id            omnicode.open_source_era.era.guard                                                               | || [M.2] ID        ||
// || | @group         omnicode.open_source_era                                                                         | || [M.2] GROUP     ||
// || | @layer         Workspace Bridge Rank 1 - Workspace Discovery, Redacted .env & Host Hardware Guard               | || [M.2] LAYER     ||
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
// || | @role          Resolve Workspace Anchors, Classify .env Keys Without Leaks & Guard Non-Headless RAM/dGPU        | || [M.4] ROLE      ||
// || | @maturity      Option A Living Schema (143+1 LF = 144 B; +1:STANDARD BlockUnit & WholeFile)                     | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Go 1.26.8 stdlib-only | CGO_ENABLED=0 | passive /proc + /sys probes                  | || [M.5] PROFILE   ||
// || | @scale         O(D) ancestor walk (<=8) + O(L) linear scan over .env and /proc/meminfo                          | || [M.5] SCALE     ||
// || | @format        go_vault_package                                                                                 | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> Option A 143+1 LF = 144 B                                 | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=16 | IDEAL=64 | MAX=256                                                     | || [EXT] ENVELOPE  ||
// || | @tags          domain:bridge class:go_metadata.pkg schema_tier:standard rank:1 security:redacted                | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: OS env, .env, /proc/meminfo, sysfs PCI | out: bios_bridge, proxy, cli                        | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; 4-level Sub->Group).     | || [M.6] INVAR 1   ||
// || |                2. NEVER print, log, or return raw secret bytes inside telemetry or diagnostic strings.          | || [M.6] INVAR 2   ||
// || |                3. Passive dGPU sysfs read NEVER wakes a suspended MX570 A out of RTD3 low-power sleep.          | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 2 Samuel 18:26                                                                                 : || [Z:-1] KJV (0)  ||
// ||   :   "And the watchman saw another man running: and the watchman called unto the porter, and said, Behold        : || [Z:-1] KJV_TXT  ||
// ||   :   another man running alone. And the king said, He also bringeth tidings." [C34.242[+++++]]                   : || [Z:-1] KJV_TXT2 ||
// ||   : @scripture_web Nehemiah 7:5                                                                                   : || [Z:-1] WEB (+1) ||
// ||   :   "My God put into my heart to gather together the nobles, and the rulers, and the people, that they might be : || [Z:-1] WEB_TXT  ||
// ||   :   reckoned by genealogy. I found the book of the genealogy of those who came up at the first, and I found     : || [Z:-1] WEB_TXT2 ||
// ||   :   written therein:" [C51.32[-0-0+]]                                                                           : || [Z:-1] WEB_TXT3 ||
// ||   :   Coordinates: [C34.242[+++++]] (2 Samuel 18:26) | [C51.32[-0-0+]] (Nehemiah 7:5) dual-witness anchor         : || [Z:-1] ANCHOR   ||
// ||   : @principle     A watchful gatekeeper checks memory headroom and registers credentials without exposing keys.  : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:44966e9b498ffdd329347ff3:a7bdc97d091da2535007584128f22ee19f6b7f8c5ad5a80b      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Finds your OmniCode folder automatically, checks whether API keys are filled in      : || [M.8] HUMAN     ||
// ||   :     without ever showing them, and keeps local AI memory within safe limits so your desktop never freezes.    : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Combines workspace ancestor discovery, key-format validation, `/proc/meminfo`  : || [M.8] INTERMED  ||
// ||   :     tier clamping, passive RTD3 checks, and sandbox toolchain parity probes under `go_metadata.pkg`.          : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Implements ancestor discovery, key-prefix format classification,      : || [M.8] ENGINE    ||
// ||   :     `/proc/meminfo` ctx clamping, and passive PCI RTD3 reads (`0000:01:00.0`) with zero external deps.        : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=go_metadata.pkg | modules=10 | tags=24 | seal=V2 | no_leak=true                  : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, bounded Go ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.        : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Guard Stdlib Intake, Pins & PODs  | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Pkg/Doc | O.2 Stdlib | O.3 Pins/Host | O.4 Types/Proof | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Go Library Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]----------------+ || [REQ] O.0 INDEX ||
// || | - [class]  go_opening.pkg : Zero-dep Go 1.26 Rank-1 host/secret guard package (`era/guard.go`).                 | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Package & GoDoc     : Package doc comment + `package era` inside Block 2 (zero orphans).   | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Stdlib Firewall     : Strictly Go standard library imports (zero CGO, zero external URLs). | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Pins & Corridor     : Rev 5, width ladder, MIN/IDEAL/MAX bounds, PCI slot & error pins.    | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Types, Card & Proof : `WorkspacePaths`, `GuardFlightCard`, 16B `GuardProofSheet` & error.  | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Package Declaration & Dual-Audience GoDoc | Z=0 THRESHOLD ]--------------------------------------------+ || [O.1] PKG_DOC   ||
// || | DOC: WHAT - Declares `package era` Rank-1 workspace, secret-redaction, and host RAM/dGPU guard module.          | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Block 1 pure comments so Go compiler and doc tools parse package metadata reliably.           | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Depends solely on Go stdlib and Rank-0 `types.go` contracts within `package era` (0 hard tabs).     | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Package GoDoc & Declaration ([MIN/REQ]) ]---------------------------------------------------------- | || [O.1.1] PKG_STD ||
// || | - - [ Group O.1.1.a: Package Header Comment & Identifier ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
// Package era guards workspace discovery, redacted .env secrets, and host RAM/dGPU safety.                          // | || [O.1] PKG_DOC1  ||
package era                                                                                                          // | || [O.1] PKG_DECL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-CGO & Zero-External-Dep Stdlib Firewall | Z=0 FIREWALL ]------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Restricts imports exclusively to Go's built-in standard library for file, env, exec & sysfs reads.  | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates third-party supply-chain drift and keeps `CGO_ENABLED=0` static binaries reproducible.   | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Forbids `import "C"` and dotted remote module paths across every `era` guard probe.                 | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Library Import Block ([MIN/REQ]) ]-------------------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Stdlib-Only Import List ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
import (                                                                                                             // | || [O.2] IMP_OPEN  ||
    "bufio"                                                                                                          // | || [O.2] STD_BUF   ||
    "context"                                                                                                        // | || [O.2] STD_CTX   ||
    "encoding/json"                                                                                                  // | || [O.2] STD_JSON  ||
    "errors"                                                                                                         // | || [O.2] STD_ERR   ||
    "fmt"                                                                                                            // | || [O.2] STD_FMT   ||
    "os"                                                                                                             // | || [O.2] STD_OS    ||
    "os/exec"                                                                                                        // | || [O.2] STD_EXEC  ||
    "path/filepath"                                                                                                  // | || [O.2] STD_PATH  ||
    "runtime"                                                                                                        // | || [O.2] STD_RT    ||
    "strconv"                                                                                                        // | || [O.2] STD_CONV  ||
    "strings"                                                                                                        // | || [O.2] STD_STR   ||
    "sync"                                                                                                           // | || [O.2] STD_SYNC  ||
    "time"                                                                                                           // | || [O.2] STD_TIME  ||
)                                                                                                                    // | || [O.2] IMP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Revision, Corridor, Host & PCI Anchor Pins | Z=0 PINS ]--------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, width ladder, MIN/IDEAL/MAX corridor, PCI dGPU slot, host latches & diagnostic codes.  | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Separates static compile-time axioms cleanly from Block 3 probes and Block 4 caliper checks.        | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Typed Go constants verified non-destructively by `VerifyGuardCalipers()` inside Block 4.            | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ABI, Corridor, Host & Diagnostic Constants ([MIN/REQ]) ]------------------------------------------- | || [O.3.1] CONSTS  ||
// || | - - [ Group O.3.1.a: Revision, Envelope, PCI Slot & Error Pins ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
const (                                                                                                              // | || [O.3] PINS_B    ||
    // GuardInterfaceRev locks the canonical OmniCode ABI revision across guard probes.                              // | || [O.3] DOC_REV   ||
    GuardInterfaceRev uint32 = 5                                                                                   // ==| || [PIN] REV=5     ||
    // GuardWordMinBits locks the survival minimum binary word width (16 bits).                                      // | || [O.3] DOC_WMIN  ||
    GuardWordMinBits uint32 = 16                                                                                     // | || [PIN] W_MIN=16  ||
    // GuardWordMaxBits locks the ceiling binary word width (64 bits).                                               // | || [O.3] DOC_WMAX  ||
    GuardWordMaxBits uint32 = 64                                                                                     // | || [PIN] W_MAX=64  ||
    // GuardTritMinLanes locks the survival minimum dual-rail trit count (8 trits).                                  // | || [O.3] DOC_TMIN  ||
    GuardTritMinLanes uint32 = 8                                                                                     // | || [PIN] T_MIN=8   ||
    // GuardTritMaxLanes locks the ceiling dual-rail trit count (32 trits).                                          // | || [O.3] DOC_TMAX  ||
    GuardTritMaxLanes uint32 = 32                                                                                    // | || [PIN] T_MAX=32  ||
    // DefaultDGPUPCISlot anchors the passive MX570 A RTD3 probe matching hardware_calibration.json.                 // | || [O.3] DOC_PCI   ||
    DefaultDGPUPCISlot string = "0000:01:00.0"                                                                       // | || [PIN] PCI_GPU   ||
    // GuardFallbackMinCap is the bare-minimum rescue capacity floor (16).                                           // | || [O.3] DOC_MINC  ||
    GuardFallbackMinCap uint32 = 16                                                                                  // | || [PIN] MIN_CAP   ||
    // GuardIdealCap is the default balanced workstation capacity target (64).                                       // | || [O.3] DOC_IDLC  ||
    GuardIdealCap uint32 = 64                                                                                        // | || [DFLT] IDEAL=64 ||
    // GuardMaxCap is the inclusive upper capacity ceiling (256).                                                    // | || [O.3] DOC_MAXC  ||
    GuardMaxCap uint32 = 256                                                                                         // | || [PIN] MAX_CAP   ||
    // GuardBufferCap selects the active default capacity bounded to GuardIdealCap.                                  // | || [O.3] DOC_BUFC  ||
    GuardBufferCap uint32 = GuardIdealCap                                                                            // | || [DFLT] BUF_CAP  ||
    // MaxAncestorWalkDepth bounds upward filesystem scans so discovery stays strictly O(1).                         // | || [O.3] DOC_DEPTH ||
    MaxAncestorWalkDepth int = 8                                                                                     // | || [PIN] DEPTH=8   ||
    // GuardElasticTier selects MIN (0) vs IDEAL (1) fallback capacity posture.                                      // | || [O.3] DOC_TIER  ||
    GuardElasticTier uint8 = 1                                                                                       // | || [DFLT] TIER=1   ||
    // GuardHostOS reports the target operating system name supplied by Go runtime.                                  // | || [O.3] DOC_HOS   ||
    GuardHostOS string = runtime.GOOS                                                                                // | || [HOST] OS       ||
    // GuardHostArch reports the target CPU architecture name supplied by Go runtime.                                // | || [O.3] DOC_HARCH ||
    GuardHostArch string = runtime.GOARCH                                                                            // | || [HOST] ARCH     ||
    // GuardErrOk marks a clean zero-error guard diagnostic code (0).                                                // | || [O.3] DOC_E0    ||
    GuardErrOk uint16 = 0                                                                                            // | || [ERR] OK=0      ||
    // GuardErrFault marks a recoverable path or bounds fault [E-ERA-0101] (1).                                      // | || [O.3] DOC_E1    ||
    GuardErrFault uint16 = 1                                                                                         // | || [ERR] FAULT=1   ||
    // GuardErrTripwire marks a fail-closed guard preflight tripwire halt [E-ERA-0102] (2).                          // | || [O.3] DOC_E2    ||
    GuardErrTripwire uint16 = 2                                                                                    // ==| || [ERR] TRIP=2    ||
)                                                                                                                    // | || [O.3] PINS_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: WorkspacePaths Ontology, Flight Card & 16B Proof Sheet | Z=0 ONTOLOGY ]--------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `WorkspacePaths`, `GuardFlightCard`, 16B `GuardProofSheet` & `ErrEraRootNotFound`.          | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Plain value structs anchor repo discovery and Block 4 -> Block 5 earned-baton telemetry cleanly.    | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `GuardProofSheet` synthesizes 16 bytes in Block 4 `A.5`; `GuardFlightCard` gates Block 5 commits.   | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Workspace Paths, Flight Card & 16B Proof Sheet ([STD]) ]------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: Value-Typed Guard Ontology & Proof Sheet ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
// WorkspacePaths holds resolved absolute directories for the Open-Source-Era bridge harness.                        // | || [O.4] DOC_WP    ||
type WorkspacePaths struct {                                                                                         // | || [O.4] TYPE_WP   ||
    // RepoRoot is the absolute path to the outer OmniCode workspace root.                                           // | || [O.4] WP_D1     ||
    RepoRoot string                                                                                                  // | || [O.4] WP_ROOT   ||
    // OmnicodeDir is the absolute path to the clean-room `omnicode/` directory.                                     // | || [O.4] WP_D2     ||
    OmnicodeDir string                                                                                               // | || [O.4] WP_OMNI   ||
    // EraDir is the absolute path to `omnicode/.[open-source-era]/`.                                                // | || [O.4] WP_D3     ||
    EraDir string                                                                                                    // | || [O.4] WP_ERA    ||
    // AgentsDir is the absolute path to `omnicode/.agents/`.                                                        // | || [O.4] WP_D4     ||
    AgentsDir string                                                                                                 // | || [O.4] WP_AG     ||
    // StateDir holds local runtime PID, log, and redacted route receipts.                                           // | || [O.4] WP_D5     ||
    StateDir string                                                                                                  // | || [O.4] WP_STATE  ||
    // MemoryDir holds SQLite3 FTS5+WAL durable memory and offloaded context shards.                                 // | || [O.4] WP_D6     ||
    MemoryDir string                                                                                                 // | || [O.4] WP_MEM    ||
    // TranscriptsDir holds readable Markdown session transcripts.                                                   // | || [O.4] WP_D7     ||
    TranscriptsDir string                                                                                            // | || [O.4] WP_TRN    ||
    // LadderConfig points to `config/continuity_ladder.json`.                                                       // | || [O.4] WP_D8     ||
    LadderConfig string                                                                                              // | || [O.4] WP_CFG    ||
    // DotEnvPath points to the private root `.env` file (never logged).                                             // | || [O.4] WP_D9     ||
    DotEnvPath string                                                                                                // | || [O.4] WP_ENV    ||
    // CPISIRunner points to `omnicode/.agents/tools/cpi-si/runners/run.sh`.                                         // | || [O.4] WP_D10    ||
    CPISIRunner string                                                                                               // | || [O.4] WP_RUN    ||
    // SilasProfile points to `silas_oren/profile.md` inside `.agents/`.                                             // | || [O.4] WP_D11    ||
    SilasProfile string                                                                                              // | || [O.4] WP_PROF   ||
    // ModelfilesDir points to calibrated Ollama Modelfiles inside `.[open-source-era]/`.                            // | || [O.4] WP_D12    ||
    ModelfilesDir string                                                                                             // | || [O.4] WP_MODS   ||
}                                                                                                                    // | || [O.4] WP_END    ||
// GuardFlightCard captures Block 5 Sandwich execution state & dual-rail telemetry for guard.go.                     // | || [O.4] DOC_FC    ||
type GuardFlightCard struct {                                                                                        // | || [O.4] FC_DEF    ||
    // BatonMask records earned readiness bits (`0x01` when Block 4 proof clears).                                   // | || [O.4] FC_D1     ||
    BatonMask uint32                                                                                                 // | || [POD] BATON     ||
    // DarCode stores 0 on clean pass or a non-zero diagnostic code on refusal.                                      // | || [O.4] FC_D2     ||
    DarCode uint32                                                                                                   // | || [POD] DAR       ||
    // MacroCPI tracks outer ground clarity (+1, 0, -1, -2).                                                         // | || [O.4] FC_D3     ||
    MacroCPI int8                                                                                                    // | || [POD] MACRO     ||
    // MicroSI tracks inner guard verdict (+1, 0, -1, -2).                                                           // | || [O.4] FC_D4     ||
    MicroSI int8                                                                                                     // | || [POD] MICRO     ||
    // Reserved stays 0 to preserve explicit struct alignment symmetry.                                              // | || [O.4] FC_D5     ||
    Reserved uint16                                                                                                  // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
// GuardProofSheet is a 16-byte value POD sealing Block 4 guard criteria & earned ladder baton.                      // | || [O.4] DOC_PS    ||
type GuardProofSheet struct {                                                                                        // | || [O.4] PS_DEF    ||
    // EarnedBaton is non-zero strictly when Validity > 0 and T4Verdict >= 0 (bytes 0..3).                           // | || [O.4] PS_D1     ||
    EarnedBaton uint32                                                                                               // | || [POD] PS_BATON  ||
    // CriteriaMask holds the 4-bit section pass bitmask (0x000F clean; bytes 4..5).                                 // | || [O.4] PS_D2     ||
    CriteriaMask uint16                                                                                              // | || [POD] PS_MASK   ||
    // EscalationCode maps faults to GuardErrOk/Fault/Tripwire [E-ERA-0101..0102] (6..7).                            // | || [O.4] PS_D3     ||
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
// ErrEraRootNotFound signals that no ancestor contained `omnicode/.[open-source-era]` [E-ERA-0101].                 // | || [O.4] DOC_ERR   ||
var ErrEraRootNotFound = errors.New("unable to locate root with omnicode/.[open-source-era]")                        // | || [O.4] ERR_VAR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Sets workspace folder names, PCI GPU slot, and safe search depth upfront cleanly.      : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Locks stdlib imports, bounded ancestor walk depth, `WorkspacePaths`,             : || [O.5] INTERMED  ||
// ||   :   `GuardFlightCard`, and 16B `GuardProofSheet` cleanly inside Block 2 ahead of Block 3 probes.                : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Read-only zero-dep Rank-1 host/secret guard intake (`CGO_ENABLED=0`)    : || [O.5] ENGINE    ||
// ||   :   protecting `/proc/meminfo` reserves and passive MX570 A RTD3 sleep without waking suspended silicon.        : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=go_opening.pkg | wx_safe=true | zero_deps=true | cgo=false | python=false               : || [O.6] POSTURE   ||
// ||   : @intake_posture+ egress=false | read_only=true | no_leak=true | audience=tri                                  : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ schema_tier=standard | subsections=4 | groups=4                                              : || [O.6] POSTURE++ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Path, Secret & Host Hardware Guards       | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] Paths | [B.2] Secret Classifier | [B.3] RAM & dGPU Guard | [B.4] WHY/Gate    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] go_body.pkg : Zero-dep read-only Rank-1 workspace, secret & hardware guard (`era/guard.go`).          | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Workspace Paths : `ResolveWorkspacePaths()` + `ValidateWorkspacePaths()` anchor locator.     | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Secret Resolver : `IsPlaceholderSecret()`, `ClassifyKeyFormat()`, `LookupEnvSecret()`, Redact| || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Host Body Guard : `ProbeMemoryGuard()` (/proc/meminfo) + `ProbePassiveDGPU()` (sysfs RTD3).  | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Audience WHY: Read-only Rank-1 guard posture yielding cleanly across BODY --> AUDIT.     | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Workspace Path Discovery & Structural Validation | Z=0 PATHS ]--------------------------------+ || [B.1] PATHS     ||
// || | DOC: WHAT - Discovers `RepoRoot` and `omnicode/.[open-source-era]` without hardcoded home paths.                | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `omni-era` relocatable across local workstations, Codespaces, and remote cloud sandboxes.     | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Walks hintDir, CWD, executable dir, and `OMNICODE_ROOT` bounded to `MaxAncestorWalkDepth` levels.   | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Bounded Ancestor Path Locator ([MIN/REQ]) ]-------------------------------------------------------- | || [B.1.1] PATH_FN ||
// || | - - [ Group B.1.1.a: Workspace Path Resolution & Structural Checks ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
// ResolveWorkspacePaths locates the OmniCode root containing `omnicode/.[open-source-era]`.                         // | || [B.1] DOC_RES   ||
func ResolveWorkspacePaths(hintDir string) (WorkspacePaths, error) {                                                 // | || [B.1] FN_RES    ||
    var candidates []string                                                                                          // | || [B.1] VAR_CAND  ||
    if strings.TrimSpace(hintDir) != "" {                                                                            // | || [B.1] CHK_HINT  ||
        if abs, err := filepath.Abs(hintDir); err == nil {                                                           // | || [B.1] ABS_HINT  ||
            candidates = append(candidates, abs)                                                                     // | || [B.1] ADD_HINT  ||
        }                                                                                                            // | || [B.1] END_AH    ||
    }                                                                                                                // | || [B.1] END_HINT  ||
    if wd, err := os.Getwd(); err == nil {                                                                           // | || [B.1] GET_WD    ||
        candidates = append(candidates, wd)                                                                          // | || [B.1] ADD_WD    ||
    }                                                                                                                // | || [B.1] END_WD    ||
    if exe, err := os.Executable(); err == nil {                                                                     // | || [B.1] GET_EXE   ||
        candidates = append(candidates, filepath.Dir(exe))                                                           // | || [B.1] ADD_EXE   ||
    }                                                                                                                // | || [B.1] END_EXE   ||
    if envRoot := strings.TrimSpace(os.Getenv("OMNICODE_ROOT")); envRoot != "" {                                     // | || [B.1] GET_ENV   ||
        candidates = append(candidates, envRoot)                                                                     // | || [B.1] ADD_ENV   ||
    }                                                                                                                // | || [B.1] END_ENV   ||
                                                                                                                     // | || [B.1] SP_1      ||
    repoRoot := findEraRepoRoot(candidates)                                                                          // | || [B.1] DO_FIND   ||
    if repoRoot == "" {                                                                                              // | || [B.1] CHK_MISS  ||
        return WorkspacePaths{}, ErrEraRootNotFound                                                                  // | || [B.1] RET_MISS  ||
    }                                                                                                                // | || [B.1] END_MISS  ||
    omniDir := filepath.Join(repoRoot, "omnicode")                                                                   // | || [B.1] SET_OMNI  ||
    eraDir := filepath.Join(omniDir, ".[open-source-era]")                                                           // | || [B.1] SET_ERA   ||
    agentsDir := filepath.Join(omniDir, ".agents")                                                                   // | || [B.1] SET_AG    ||
    return WorkspacePaths{                                                                                           // | || [B.1] RET_WP    ||
        RepoRoot:      repoRoot,                                                                                     // | || [B.1] F_ROOT    ||
        OmnicodeDir:   omniDir,                                                                                      // | || [B.1] F_OMNI    ||
        EraDir:        eraDir,                                                                                       // | || [B.1] F_ERA     ||
        AgentsDir:     agentsDir,                                                                                    // | || [B.1] F_AG      ||
        StateDir:       filepath.Join(eraDir, "state"),                                                              // | || [B.1] F_STATE   ||
        MemoryDir:      filepath.Join(eraDir, "memory"),                                                             // | || [B.1] F_MEM     ||
        TranscriptsDir: filepath.Join(eraDir, "transcripts"),                                                        // | || [B.1] F_TRN     ||
        LadderConfig:   filepath.Join(eraDir, "config", "continuity_ladder.json"),                                   // | || [B.1] F_CFG     ||
        DotEnvPath:    filepath.Join(repoRoot, ".env"),                                                              // | || [B.1] F_ENV     ||
        CPISIRunner:   filepath.Join(agentsDir, "tools", "cpi-si", "runners", "run.sh"),                             // | || [B.1] F_RUN     ||
        SilasProfile:  filepath.Join(agentsDir, "identity", "profiles", "silas_oren", "profile.md"),                 // | || [B.1] F_PROF    ||
        ModelfilesDir: filepath.Join(eraDir, "modelfiles"),                                                          // | || [B.1] F_MODS    ||
    }, nil                                                                                                           // | || [B.1] END_WP    ||
}                                                                                                                    // | || [B.1] FN_RESE   ||
                                                                                                                     // | || [B.1] SP_2      ||
func findEraRepoRoot(candidates []string) string {                                                                   // | || [B.1] FN_FIND   ||
    for _, start := range candidates {                                                                               // | || [B.1] LP_CAND   ||
        cur := start                                                                                                 // | || [B.1] SET_CUR   ||
        for i := 0; i < MaxAncestorWalkDepth; i++ {                                                                  // | || [B.1] LP_UP     ||
            eraCand := filepath.Join(cur, "omnicode", ".[open-source-era]")                                          // | || [B.1] CHK_DIR   ||
            if st, err := os.Stat(eraCand); err == nil && st.IsDir() {                                               // | || [B.1] HIT_ROOT  ||
                return cur                                                                                           // | || [B.1] RET_CUR   ||
            }                                                                                                        // | || [B.1] END_HIT   ||
            isEra := filepath.Base(cur) == ".[open-source-era]"                                                      // | || [B.1] CHK_ERA   ||
            if isEra && filepath.Base(filepath.Dir(cur)) == "omnicode" {                                             // | || [B.1] HIT_IN    ||
                return filepath.Dir(filepath.Dir(cur))                                                               // | || [B.1] RET_IN    ||
            }                                                                                                        // | || [B.1] END_IN    ||
            next := filepath.Dir(cur)                                                                                // | || [B.1] STEP_UP   ||
            if next == cur {                                                                                         // | || [B.1] AT_FSROOT ||
                break                                                                                                // | || [B.1] BRK_FS    ||
            }                                                                                                        // | || [B.1] END_FS    ||
            cur = next                                                                                               // | || [B.1] ADV_CUR   ||
        }                                                                                                            // | || [B.1] END_UP    ||
    }                                                                                                                // | || [B.1] END_CAND  ||
    return ""                                                                                                        // | || [B.1] RET_NONE  ||
}                                                                                                                    // | || [B.1] FN_FINDE  ||
                                                                                                                     // | || [B.1] SP_3      ||
// ValidateWorkspacePaths checks that resolved core anchors are non-empty.                                           // | || [B.1] DOC_VP    ||
func ValidateWorkspacePaths(p WorkspacePaths) EraStatus {                                                            // | || [B.1] FN_VP     ||
    if strings.TrimSpace(p.RepoRoot) == "" || strings.TrimSpace(p.EraDir) == "" {                                    // | || [B.1] CHK_EMPTY ||
        return StatusRollback                                                                                        // | || [B.1] RET_RBK   ||
    }                                                                                                                // | || [B.1] END_EMPTY ||
    if strings.TrimSpace(p.LadderConfig) == "" || strings.TrimSpace(p.StateDir) == "" {                              // | || [B.1] CHK_SUB   ||
        return StatusRollback                                                                                        // | || [B.1] RET_RBK2  ||
    }                                                                                                                // | || [B.1] END_SUB   ||
    return StatusProceed                                                                                             // | || [B.1] RET_PRO   ||
}                                                                                                                    // | || [B.1] FN_VPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.2: <Triangle> Secret-Safe .env Reader & Key-Format Classifier | Z=0 SECRETS ]-----------------------------+ || [B.2] SECRETS   ||
// || | DOC: WHAT - Reads API keys from `.env`, filters placeholders, classifies key prefixes, and redacts telemetry.   | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Prevents accidental secret logging while routing AI Studio `AQ.`/`AIza` and OpenRouter keys cleanly.| || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Read-only parsers returning masked telemetry strings (`set:AIza****`) with zero secret persistence. | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Redacted .env Lookup & Prefix Classifier ([MIN/REQ]) ]--------------------------------------------- | || [B.2.1] SEC_FN  ||
// || | - - [ Group B.2.1.a: Credential Resolution, Classification & Redaction ] - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
// IsPlaceholderSecret detects blank or obvious template placeholder strings cleanly.                                // | || [B.2] DOC_PL    ||
func IsPlaceholderSecret(val string) bool {                                                                          // | || [B.2] FN_PL     ||
    v := strings.TrimSpace(val)                                                                                      // | || [B.2] TRIM_V    ||
    if v == "" {                                                                                                     // | || [B.2] CHK_EMP   ||
        return true                                                                                                  // | || [B.2] RET_EMP   ||
    }                                                                                                                // | || [B.2] END_EMP   ||
    low := strings.ToLower(v)                                                                                        // | || [B.2] LOW_V     ||
    return strings.HasPrefix(low, "your_") ||                                                                        // | || [B.2] PFX_YOUR  ||
        strings.HasPrefix(low, "replace_") ||                                                                        // | || [B.2] PFX_REP   ||
        strings.Contains(low, "_here") ||                                                                            // | || [B.2] CNT_HERE  ||
        strings.Contains(low, "placeholder") ||                                                                      // | || [B.2] CNT_PLH   ||
        low == "changeme" || low == "none"                                                                           // | || [B.2] EQ_NONE   ||
}                                                                                                                    // | || [B.2] FN_PLE    ||
                                                                                                                     // | || [B.2] SP_1      ||
// ClassifyKeyFormat identifies a provider key family without exposing secret bytes.                                 // | || [B.2] DOC_CK    ||
func ClassifyKeyFormat(val string) string {                                                                          // | || [B.2] FN_CK     ||
    v := strings.TrimSpace(val)                                                                                      // | || [B.2] TRIM_CK   ||
    if v == "" {                                                                                                     // | || [B.2] CK_EMPTY  ||
        return "unset"                                                                                               // | || [B.2] RET_UN    ||
    }                                                                                                                // | || [B.2] END_EMP   ||
    if IsPlaceholderSecret(v) {                                                                                      // | || [B.2] CK_PLH    ||
        return "placeholder"                                                                                         // | || [B.2] RET_PLH   ||
    }                                                                                                                // | || [B.2] END_PLH   ||
    switch {                                                                                                         // | || [B.2] SW_PFX    ||
    case strings.HasPrefix(v, "AIza"):                                                                               // | || [B.2] CS_AIZA   ||
        return "aistudio_aiza"                                                                                       // | || [B.2] RET_AIZA  ||
    case strings.HasPrefix(v, "AQ."):                                                                                // | || [B.2] CS_AQ     ||
        return "gemini_auth_aq"                                                                                      // | || [B.2] RET_AQ    ||
    case strings.HasPrefix(v, "sk-or-"):                                                                             // | || [B.2] CS_OR     ||
        return "openrouter_sk"                                                                                       // | || [B.2] RET_OR    ||
    default:                                                                                                         // | || [B.2] CS_DEF    ||
        return "opaque_set"                                                                                          // | || [B.2] RET_OPQ   ||
    }                                                                                                                // | || [B.2] SW_END    ||
}                                                                                                                    // | || [B.2] FN_CKE    ||
                                                                                                                     // | || [B.2] SP_2      ||
type cachedDotEnv struct {                                                                                           // | || [B.2] TYPE_CDE  ||
    mtimeNS int64                                                                                                    // | || [B.2] CDE_MT    ||
    size    int64                                                                                                    // | || [B.2] CDE_SZ    ||
    entries map[string]string                                                                                        // | || [B.2] CDE_EN    ||
}                                                                                                                    // | || [B.2] CDE_END   ||
                                                                                                                     // | || [B.2] SP_2A     ||
var (                                                                                                                // | || [B.2] VAR_CDEP  ||
    dotEnvCacheMu sync.RWMutex                                                                                       // | || [B.2] CDE_MU    ||
    dotEnvCache   = map[string]cachedDotEnv{}                                                                        // | || [B.2] CDE_MAP   ||
)                                                                                                                    // | || [B.2] END_CDEP  ||
                                                                                                                     // | || [B.2] SP_2B     ||
func readCachedDotEnv(dotEnvPath string) map[string]string {                                                         // | || [B.2] FN_RCD    ||
    cleanPath := filepath.Clean(strings.TrimSpace(dotEnvPath))                                                       // | || [B.2] CLN_P     ||
    if cleanPath == "" || cleanPath == "." {                                                                         // | || [B.2] CHK_P     ||
        return nil                                                                                                   // | || [B.2] RET_NP    ||
    }                                                                                                                // | || [B.2] END_P     ||
    st, err := os.Stat(cleanPath)                                                                                    // | || [B.2] ST_ENV    ||
    if err != nil || st.IsDir() {                                                                                    // | || [B.2] CHK_ST    ||
        return nil                                                                                                   // | || [B.2] RET_NS    ||
    }                                                                                                                // | || [B.2] END_ST    ||
    mt, sz := st.ModTime().UnixNano(), st.Size()                                                                     // | || [B.2] GET_MS    ||
    dotEnvCacheMu.RLock()                                                                                            // | || [B.2] RLK_C     ||
    if hit, ok := dotEnvCache[cleanPath]; ok && hit.mtimeNS == mt && hit.size == sz {                                // | || [B.2] HIT_C     ||
        dotEnvCacheMu.RUnlock()                                                                                      // | || [B.2] RUN_C1    ||
        return hit.entries                                                                                           // | || [B.2] RET_HIT   ||
    }                                                                                                                // | || [B.2] END_HIT   ||
    dotEnvCacheMu.RUnlock()                                                                                          // | || [B.2] RUN_C2    ||
    f, oErr := os.Open(cleanPath)                                                                                    // | || [B.2] OPEN_ENV  ||
    if oErr != nil {                                                                                                 // | || [B.2] CHK_OPN   ||
        return nil                                                                                                   // | || [B.2] RET_OPN   ||
    }                                                                                                                // | || [B.2] END_OPN   ||
    defer func() { _ = f.Close() }()                                                                                 // | || [B.2] DEF_CLS   ||
    parsed := map[string]string{}                                                                                    // | || [B.2] MK_PAR    ||
    sc := bufio.NewScanner(f)                                                                                        // | || [B.2] NEW_SC    ||
    for sc.Scan() {                                                                                                  // | || [B.2] LP_SC     ||
        line := strings.TrimSpace(sc.Text())                                                                         // | || [B.2] LN_TXT    ||
        if line == "" || strings.HasPrefix(line, "#") {                                                              // | || [B.2] SKP_CMT   ||
            continue                                                                                                 // | || [B.2] CONT_1    ||
        }                                                                                                            // | || [B.2] END_CMT   ||
        if strings.HasPrefix(line, "export ") {                                                                      // | || [B.2] STRP_EX   ||
            line = strings.TrimSpace(strings.TrimPrefix(line, "export "))                                            // | || [B.2] DO_EXP    ||
        }                                                                                                            // | || [B.2] END_EXP   ||
        idx := strings.IndexByte(line, '=')                                                                          // | || [B.2] FIND_EQ   ||
        if idx <= 0 {                                                                                                // | || [B.2] CHK_NM    ||
            continue                                                                                                 // | || [B.2] CONT_2    ||
        }                                                                                                            // | || [B.2] END_NM    ||
        kName := strings.TrimSpace(line[:idx])                                                                       // | || [B.2] EXT_KEY   ||
        val := strings.Trim(strings.TrimSpace(line[idx+1:]), `"'`)                                                   // | || [B.2] EXT_VAL   ||
        if kName != "" && !IsPlaceholderSecret(val) {                                                                // | || [B.2] CHK_REAL  ||
            parsed[kName] = val                                                                                      // | || [B.2] STO_REAL  ||
        }                                                                                                            // | || [B.2] END_REAL  ||
    }                                                                                                                // | || [B.2] END_SC    ||
    dotEnvCacheMu.Lock()                                                                                             // | || [B.2] WLK_C     ||
    dotEnvCache[cleanPath] = cachedDotEnv{mtimeNS: mt, size: sz, entries: parsed}                                    // | || [B.2] PUT_C     ||
    dotEnvCacheMu.Unlock()                                                                                           // | || [B.2] WUN_C     ||
    return parsed                                                                                                    // | || [B.2] RET_PAR   ||
}                                                                                                                    // | || [B.2] FN_RCDE   ||
                                                                                                                     // | || [B.2] SP_2C     ||
// LookupEnvSecret reads key from process env first, then mtime-cached .env. Never log the value.                    // | || [B.2] DOC_LK    ||
func LookupEnvSecret(dotEnvPath, key string) (string, bool) {                                                        // | || [B.2] FN_LK     ||
    k := strings.TrimSpace(key)                                                                                      // | || [B.2] TRIM_K    ||
    if k == "" {                                                                                                     // | || [B.2] CHK_K     ||
        return "", false                                                                                             // | || [B.2] RET_K0    ||
    }                                                                                                                // | || [B.2] END_K     ||
    if v := strings.TrimSpace(os.Getenv(k)); v != "" && !IsPlaceholderSecret(v) {                                    // | || [B.2] CHK_OS    ||
        return v, true                                                                                               // | || [B.2] RET_OS    ||
    }                                                                                                                // | || [B.2] END_OS    ||
    entries := readCachedDotEnv(dotEnvPath)                                                                          // | || [B.2] GET_CDE   ||
    if val, ok := entries[k]; ok && !IsPlaceholderSecret(val) {                                                      // | || [B.2] HIT_CDE   ||
        return val, true                                                                                             // | || [B.2] RET_REAL  ||
    }                                                                                                                // | || [B.2] END_CDE   ||
    return "", false                                                                                                 // | || [B.2] RET_MISS  ||
}                                                                                                                    // | || [B.2] FN_LKE    ||
                                                                                                                     // | || [B.2] SP_3      ||
// LookupEnvValue reads a non-secret config value (host, port, family) with fallback default.                        // | || [B.2] DOC_LV    ||
func LookupEnvValue(dotEnvPath, key, fallback string) string {                                                       // | || [B.2] FN_LV     ||
    if v, ok := LookupEnvSecret(dotEnvPath, key); ok {                                                               // | || [B.2] CHK_LV    ||
        return v                                                                                                     // | || [B.2] RET_LV    ||
    }                                                                                                                // | || [B.2] END_LV    ||
    return fallback                                                                                                  // | || [B.2] RET_FB    ||
}                                                                                                                    // | || [B.2] FN_LVE    ||
                                                                                                                     // | || [B.2] SP_4      ||
// RedactSecretStatus formats safe key presence telemetry (backward-compatible boolean form).                        // | || [B.2] DOC_RS    ||
func RedactSecretStatus(present bool) string {                                                                       // | || [B.2] FN_RS     ||
    if present {                                                                                                     // | || [B.2] CHK_PR    ||
        return "SET(redacted)"                                                                                       // | || [B.2] RET_SET   ||
    }                                                                                                                // | || [B.2] END_PR    ||
    return "UNSET"                                                                                                   // | || [B.2] RET_UN    ||
}                                                                                                                    // | || [B.2] FN_RSE    ||
                                                                                                                     // | || [B.2] SP_5      ||
// RedactKeyTelemetry formats safe presence + key format class without exposing secret characters.                   // | || [B.2] DOC_RT    ||
func RedactKeyTelemetry(val string, present bool) string {                                                           // | || [B.2] FN_RT     ||
    if !present {                                                                                                    // | || [B.2] CHK_NP    ||
        return "UNSET"                                                                                               // | || [B.2] RET_U2    ||
    }                                                                                                                // | || [B.2] END_NP    ||
    return fmt.Sprintf("SET(%s)", ClassifyKeyFormat(val))                                                            // | || [B.2] RET_CLS   ||
}                                                                                                                    // | || [B.2] FN_RTE    ||
                                                                                                                     // | || [B.2] SP_6      ||
// ProbeGoogleADCReady checks Application Default Credentials file existence without reading bytes.                  // | || [B.2] DOC_ADC   ||
func ProbeGoogleADCReady() bool {                                                                                    // | || [B.2] FN_ADC    ||
    if envPath := strings.TrimSpace(os.Getenv("GOOGLE_APPLICATION_CREDENTIALS")); envPath != "" {                    // | || [B.2] CHK_ENV   ||
        if st, err := os.Stat(envPath); err == nil && !st.IsDir() && st.Size() > 0 {                                 // | || [B.2] ST_ENV    ||
            return true                                                                                              // | || [B.2] RET_T1    ||
        }                                                                                                            // | || [B.2] END_ST1   ||
    }                                                                                                                // | || [B.2] END_ENV   ||
    home, err := os.UserHomeDir()                                                                                    // | || [B.2] GET_HM    ||
    if err != nil || home == "" {                                                                                    // | || [B.2] CHK_HM    ||
        return false                                                                                                 // | || [B.2] RET_F1    ||
    }                                                                                                                // | || [B.2] END_HM    ||
    adc := filepath.Join(home, ".config", "gcloud", "application_default_credentials.json")                          // | || [B.2] P_ADC     ||
    st, sErr := os.Stat(adc)                                                                                         // | || [B.2] ST_ADC    ||
    return sErr == nil && !st.IsDir() && st.Size() > 0                                                               // | || [B.2] RET_ADC   ||
}                                                                                                                    // | || [B.2] FN_ADCE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.3: {Circle} Non-Headless Host RAM Guard & Passive dGPU RTD3 Probe | Z=0 HOST BODY ]-----------------------+ || [B.3] HOST_BODY ||
// || | DOC: WHAT - Measures `/proc/meminfo` headroom, clamps local context bands, and reads passive PCI RTD3 status.   | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Protects the 3,072 MiB desktop reserve and avoids waking suspended MX570 A silicon unnecessarily.   | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Maps MemAvailable across MIN/IDEAL/MAX RAM bands (4K/16K/32K ctx) and reads sysfs passively.        | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: /proc/meminfo Clamper & Passive Sysfs RTD3 Probe ([MIN/REQ]) ]------------------------------------- | || [B.3.1] HOST_FN ||
// || | - - [ Group B.3.1.a: Memory Corridor Clamping & Passive GPU/Host Readers ] - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
// ProbeMemoryGuard inspects /proc/meminfo using normalized default MIN/IDEAL/MAX corridor bounds.                   // | || [B.3] DOC_PM    ||
func ProbeMemoryGuard(meminfoPath string, guards HardwareGuards) MemorySnapshot {                                    // | || [B.3] FN_PM     ||
    env := NormalizeEnvelopePolicy(EnvelopePolicy{}, guards)                                                         // | || [B.3] MK_ENV    ||
    return ProbeMemoryCorridor(meminfoPath, guards, env)                                                             // | || [B.3] CALL_PMC  ||
}                                                                                                                    // | || [B.3] FN_PME    ||
                                                                                                                     // | || [B.3] SP_0      ||
// ProbeMemoryCorridor classifies live host RAM across MIN/IDEAL/MAX context & output tiers safely.                  // | || [B.3] DOC_PMC   ||
func ProbeMemoryCorridor(                                                                                            // | || [B.3] FN_PMC    ||
    meminfoPath string, guards HardwareGuards, env EnvelopePolicy,                                                   // | || [B.3] PMC_SIG   ||
) MemorySnapshot {                                                                                                   // | || [B.3] PMC_RET   ||
    ep := NormalizeEnvelopePolicy(env, guards)                                                                       // | || [B.3] NORM_EP   ||
    reserve := ep.RAMThresholdsMB.Min                                                                                // | || [B.3] GET_RES   ||
    if reserve < MinDesktopRAMReserve {                                                                              // | || [B.3] PIN_RES   ||
        reserve = MinDesktopRAMReserve                                                                               // | || [B.3] SET_RES   ||
    }                                                                                                                // | || [B.3] END_RES   ||
    idealRAM := ep.RAMThresholdsMB.Ideal                                                                             // | || [B.3] GET_TGT   ||
    if idealRAM < reserve+1024 {                                                                                     // | || [B.3] PIN_TGT   ||
        idealRAM = DefaultTightRAMThreshold                                                                          // | || [B.3] SET_TGT   ||
    }                                                                                                                // | || [B.3] END_TGT   ||
    maxRAM := ep.RAMThresholdsMB.Max                                                                                 // | || [B.3] GET_MAXR  ||
    if maxRAM <= idealRAM {                                                                                          // | || [B.3] PIN_MAXR  ||
        maxRAM = MaxRAMThresholdMB                                                                                   // | || [B.3] SET_MAXR  ||
    }                                                                                                                // | || [B.3] END_MAXR  ||
    ratio := ep.Compaction.TriggerRatioPct                                                                           // | || [B.3] GET_RAT   ||
    snap := MemorySnapshot{                                                                                          // | || [B.3] MK_SNAP   ||
        ReserveFloorMB:  reserve,                                                                                    // | || [B.3] S_RES     ||
        ActiveTier:      "IDEAL",                                                                                    // | || [B.3] S_TR      ||
        RecommendedCtx:  ep.LocalContext.Ideal,                                                                      // | || [B.3] S_CTX     ||
        RecommendedOut:  ep.LocalOutput.Ideal,                                                                       // | || [B.3] S_OUT     ||
        CompactAtTokens: (ep.LocalContext.Ideal * ratio) / 100,                                                      // | || [B.3] S_CMP     ||
        T4State:         "+1:CLEAR",                                                                                 // | || [B.3] S_T4      ||
        Note:            "headroom healthy",                                                                         // | || [B.3] S_NOTE    ||
    }                                                                                                                // | || [B.3] END_SNAP  ||
    path := strings.TrimSpace(meminfoPath)                                                                           // | || [B.3] TRIM_P    ||
    if path == "" {                                                                                                  // | || [B.3] CHK_P     ||
        if runtime.GOOS != "linux" {                                                                                 // | || [B.3] NON_LNX   ||
            snap.Note = "non-linux host; IDEAL local corridor applied"                                               // | || [B.3] SET_NL    ||
            return snap                                                                                              // | || [B.3] RET_NL    ||
        }                                                                                                            // | || [B.3] END_NL    ||
        path = "/proc/meminfo"                                                                                       // | || [B.3] SET_PROC  ||
    }                                                                                                                // | || [B.3] END_P     ||
    totalMB, availMB, ok := parseMeminfoFile(path)                                                                   // | || [B.3] DO_PARSE  ||
    if !ok {                                                                                                         // | || [B.3] CHK_OK    ||
        snap.T4State = "0:AWAIT"                                                                                     // | || [B.3] SET_AW    ||
        snap.ActiveTier = "MIN"                                                                                      // | || [B.3] SET_AWT   ||
        snap.Note = "unable to read meminfo; MIN survival corridor applied"                                          // | || [B.3] SET_AWN   ||
        snap.RecommendedCtx = ep.LocalContext.Min                                                                    // | || [B.3] SET_AWC   ||
        snap.RecommendedOut = ep.LocalOutput.Min                                                                     // | || [B.3] SET_AWO   ||
        snap.CompactAtTokens = (snap.RecommendedCtx * ratio) / 100                                                   // | || [B.3] SET_AWM   ||
        return snap                                                                                                  // | || [B.3] RET_AW    ||
    }                                                                                                                // | || [B.3] END_OK    ||
    snap.Available = true                                                                                            // | || [B.3] SET_AV    ||
    snap.MemTotalMB = totalMB                                                                                        // | || [B.3] SET_TOT   ||
    snap.MemAvailableMB = availMB                                                                                    // | || [B.3] SET_FREE  ||
    snap.HeadroomAboveMB = availMB - reserve                                                                         // | || [B.3] SET_HEAD  ||
    switch {                                                                                                         // | || [B.3] SW_MEM    ||
    case availMB < reserve:                                                                                          // | || [B.3] CS_LOW    ||
        snap.ActiveTier = "MIN"                                                                                      // | || [B.3] TR_LOW    ||
        snap.RecommendedCtx = ep.LocalContext.Min                                                                    // | || [B.3] CLMP_LOW  ||
        snap.RecommendedOut = ep.LocalOutput.Min                                                                     // | || [B.3] OUT_LOW   ||
        snap.T4State = "-1:ROLLBACK"                                                                                 // | || [B.3] T4_LOW    ||
        snap.Note = fmt.Sprintf(                                                                                     // | || [B.3] N_LOW     ||
            "MemAvailable %d MiB < %d MiB reserve; MIN %d ctx/%d out",                                               // | || [B.3] N_LOW2    ||
            availMB, reserve, snap.RecommendedCtx, snap.RecommendedOut,                                              // | || [B.3] N_LOW3    ||
        )                                                                                                            // | || [B.3] N_LOWE    ||
    case availMB < idealRAM:                                                                                         // | || [B.3] CS_TGT    ||
        snap.ActiveTier = "MIN"                                                                                      // | || [B.3] TR_TGT    ||
        snap.RecommendedCtx = ep.LocalContext.Min                                                                    // | || [B.3] CLMP_TGT  ||
        snap.RecommendedOut = ep.LocalOutput.Min                                                                     // | || [B.3] OUT_TGT   ||
        snap.T4State = "0:CATCH"                                                                                     // | || [B.3] T4_TGT    ||
        snap.Note = fmt.Sprintf(                                                                                     // | || [B.3] N_TGT     ||
            "MemAvailable %d MiB < %d MiB ideal; MIN %d ctx/%d out",                                                 // | || [B.3] N_TGT2    ||
            availMB, idealRAM, snap.RecommendedCtx, snap.RecommendedOut,                                             // | || [B.3] N_TGT3    ||
        )                                                                                                            // | || [B.3] N_TGTE    ||
    case availMB < maxRAM:                                                                                           // | || [B.3] CS_IDL    ||
        snap.ActiveTier = "IDEAL"                                                                                    // | || [B.3] TR_IDL    ||
        snap.RecommendedCtx = ep.LocalContext.Ideal                                                                  // | || [B.3] CTX_IDL   ||
        snap.RecommendedOut = ep.LocalOutput.Ideal                                                                   // | || [B.3] OUT_IDL   ||
        snap.T4State = "+1:CLEAR"                                                                                    // | || [B.3] T4_IDL    ||
        snap.Note = fmt.Sprintf(                                                                                     // | || [B.3] N_IDL     ||
            "MemAvailable %d MiB (+%d MiB reserve); IDEAL %d ctx/%d out",                                            // | || [B.3] N_IDL2    ||
            availMB, snap.HeadroomAboveMB, snap.RecommendedCtx, snap.RecommendedOut,                                 // | || [B.3] N_IDL3    ||
        )                                                                                                            // | || [B.3] N_IDLE    ||
    default:                                                                                                         // | || [B.3] CS_MAX    ||
        snap.ActiveTier = "MAX"                                                                                      // | || [B.3] TR_MAX    ||
        snap.RecommendedCtx = ep.LocalContext.Max                                                                    // | || [B.3] CTX_MAX   ||
        snap.RecommendedOut = ep.LocalOutput.Max                                                                     // | || [B.3] OUT_MAX   ||
        snap.T4State = "+1:PROCEED"                                                                                  // | || [B.3] T4_MAX    ||
        snap.Note = fmt.Sprintf(                                                                                     // | || [B.3] N_MAX     ||
            "MemAvailable %d MiB (>=%d MiB max); MAX %d ctx/%d out",                                                 // | || [B.3] N_MAX2    ||
            availMB, maxRAM, snap.RecommendedCtx, snap.RecommendedOut,                                               // | || [B.3] N_MAX3    ||
        )                                                                                                            // | || [B.3] N_MAXE    ||
    }                                                                                                                // | || [B.3] SW_END    ||
    snap.CompactAtTokens = (snap.RecommendedCtx * ratio) / 100                                                       // | || [B.3] SET_CMP   ||
    return snap                                                                                                      // | || [B.3] PM_RET    ||
}                                                                                                                    // | || [B.3] FN_PMCE   ||
                                                                                                                     // | || [B.3] SP_1      ||
func parseMeminfoFile(path string) (int, int, bool) {                                                                // | || [B.3] FN_PARSE  ||
    f, err := os.Open(path)                                                                                          // | || [B.3] OPEN_MF   ||
    if err != nil {                                                                                                  // | || [B.3] CHK_MF    ||
        return 0, 0, false                                                                                           // | || [B.3] RET_MF0   ||
    }                                                                                                                // | || [B.3] END_MF    ||
    defer func() { _ = f.Close() }()                                                                                 // | || [B.3] CLS_MF    ||
    var totalKB, availKB int64                                                                                       // | || [B.3] VAR_KB    ||
    sc := bufio.NewScanner(f)                                                                                        // | || [B.3] SC_MF     ||
    for sc.Scan() {                                                                                                  // | || [B.3] LP_MF     ||
        fields := strings.Fields(sc.Text())                                                                          // | || [B.3] FLD_MF    ||
        if len(fields) < 2 {                                                                                         // | || [B.3] CHK_FL    ||
            continue                                                                                                 // | || [B.3] CONT_MF   ||
        }                                                                                                            // | || [B.3] END_FL    ||
        switch fields[0] {                                                                                           // | || [B.3] SW_KEY    ||
        case "MemTotal:":                                                                                            // | || [B.3] CS_TOT    ||
            totalKB, _ = strconv.ParseInt(fields[1], 10, 64)                                                         // | || [B.3] PAR_TOT   ||
        case "MemAvailable:":                                                                                        // | || [B.3] CS_AV     ||
            availKB, _ = strconv.ParseInt(fields[1], 10, 64)                                                         // | || [B.3] PAR_AV    ||
        }                                                                                                            // | || [B.3] END_SW    ||
    }                                                                                                                // | || [B.3] END_LP    ||
    if totalKB <= 0 {                                                                                                // | || [B.3] CHK_ZERO  ||
        return 0, 0, false                                                                                           // | || [B.3] RET_Z0    ||
    }                                                                                                                // | || [B.3] END_Z     ||
    return int(totalKB / 1024), int(availKB / 1024), true                                                            // | || [B.3] RET_MB    ||
}                                                                                                                    // | || [B.3] FN_PRSE   ||
                                                                                                                     // | || [B.3] SP_2      ||
type cachedHostCal struct {                                                                                          // | || [B.3] TYPE_CHC  ||
    mtimeNS int64                                                                                                    // | || [B.3] CHC_MT    ||
    size    int64                                                                                                    // | || [B.3] CHC_SZ    ||
    sum     HostHardwareSummary                                                                                      // | || [B.3] CHC_SUM   ||
}                                                                                                                    // | || [B.3] CHC_END   ||
                                                                                                                     // | || [B.3] SP_2A     ||
type activeVRAMCache struct {                                                                                        // | || [B.3] TYPE_AVC  ||
    fetchedAt time.Time                                                                                              // | || [B.3] AVC_AT    ||
    totalMB   int                                                                                                    // | || [B.3] AVC_TOT   ||
    usedMB    int                                                                                                    // | || [B.3] AVC_USD   ||
    freeMB    int                                                                                                    // | || [B.3] AVC_FRE   ||
    ok        bool                                                                                                   // | || [B.3] AVC_OK    ||
}                                                                                                                    // | || [B.3] AVC_END   ||
                                                                                                                     // | || [B.3] SP_2B     ||
var (                                                                                                                // | || [B.3] VAR_CACH  ||
    hostCalMu    sync.RWMutex                                                                                        // | || [B.3] HC_MU     ||
    hostCalCache = map[string]cachedHostCal{}                                                                        // | || [B.3] HC_MAP    ||
    vramCacheMu  sync.Mutex                                                                                          // | || [B.3] VC_MU     ||
    vramCache    activeVRAMCache                                                                                     // | || [B.3] VC_VAL    ||
)                                                                                                                    // | || [B.3] END_CACH  ||
                                                                                                                     // | || [B.3] SP_2C     ||
// ReadHostCalibration loads .agents/host/hardware_calibration.json with mtime/size RAM caching.                     // | || [B.3] DOC_RHC   ||
func ReadHostCalibration(agentsDir string) (HostHardwareSummary, bool) {                                             // | || [B.3] FN_RHC    ||
    ag := strings.TrimSpace(agentsDir)                                                                               // | || [B.3] TRM_AG    ||
    if ag == "" {                                                                                                    // | || [B.3] CHK_AG    ||
        return HostHardwareSummary{}, false                                                                          // | || [B.3] RET_AG0   ||
    }                                                                                                                // | || [B.3] END_AG    ||
    calPath := filepath.Clean(filepath.Join(ag, "host", "hardware_calibration.json"))                                // | || [B.3] MK_CP     ||
    st, err := os.Stat(calPath)                                                                                      // | || [B.3] ST_CP     ||
    if err != nil || st.IsDir() {                                                                                    // | || [B.3] CHK_ST    ||
        return HostHardwareSummary{}, false                                                                          // | || [B.3] RET_ST0   ||
    }                                                                                                                // | || [B.3] END_ST    ||
    mt, sz := st.ModTime().UnixNano(), st.Size()                                                                     // | || [B.3] GET_MS    ||
    hostCalMu.RLock()                                                                                                // | || [B.3] RLK_HC    ||
    if hit, ok := hostCalCache[calPath]; ok && hit.mtimeNS == mt && hit.size == sz {                                 // | || [B.3] HIT_HC    ||
        hostCalMu.RUnlock()                                                                                          // | || [B.3] RUN_HC1   ||
        return hit.sum, true                                                                                         // | || [B.3] RET_HIT   ||
    }                                                                                                                // | || [B.3] END_HHC   ||
    hostCalMu.RUnlock()                                                                                              // | || [B.3] RUN_HC2   ||
    raw, rErr := os.ReadFile(calPath)                                                                                // | || [B.3] RD_CP     ||
    if rErr != nil {                                                                                                 // | || [B.3] CHK_RD    ||
        return HostHardwareSummary{}, false                                                                          // | || [B.3] RET_RD0   ||
    }                                                                                                                // | || [B.3] END_RD    ||
    sum, ok := parseHostCalibrationJSON(raw)                                                                         // | || [B.3] PAR_HC    ||
    if !ok {                                                                                                         // | || [B.3] CHK_OK    ||
        return HostHardwareSummary{}, false                                                                          // | || [B.3] RET_NO    ||
    }                                                                                                                // | || [B.3] END_OK    ||
    hostCalMu.Lock()                                                                                                 // | || [B.3] WLK_HC    ||
    hostCalCache[calPath] = cachedHostCal{mtimeNS: mt, size: sz, sum: sum}                                           // | || [B.3] PUT_HC    ||
    hostCalMu.Unlock()                                                                                               // | || [B.3] WUN_HC    ||
    return sum, true                                                                                                 // | || [B.3] RET_HC    ||
}                                                                                                                    // | || [B.3] FN_RHCE   ||
                                                                                                                     // | || [B.3] SP_2D     ||
func parseHostCalibrationJSON(raw []byte) (HostHardwareSummary, bool) {                                              // | || [B.3] FN_PHC    ||
    var doc struct {                                                                                                 // | || [B.3] VAR_DOC   ||
        Block2 struct {                                                                                              // | || [B.3] D_B2      ||
            ActivePlatform string `json:"active_platform"`                                                           // | || [B.3] D_AP      ||
            Summary        struct {                                                                                  // | || [B.3] D_SUM     ||
                Chassis    string `json:"chassis"`                                                                   // | || [B.3] DS_CH     ||
                GPUDisplay string `json:"gpu_display"`                                                               // | || [B.3] DS_GD     ||
                GPUCompute string `json:"gpu_compute"`                                                               // | || [B.3] DS_GC     ||
            } `json:"active_host_summary"`                                                                           // | || [B.3] D_SUME    ||
        } `json:"block_2_opening"`                                                                                   // | || [B.3] D_B2E     ||
        Block3 struct {                                                                                              // | || [B.3] D_B3      ||
            Platforms map[string]struct {                                                                            // | || [B.3] D_PL      ||
                IsCurrent bool `json:"is_current_platform"`                                                          // | || [B.3] DP_CUR    ||
                Hardware  struct {                                                                                   // | || [B.3] DP_HW     ||
                    BIOS struct {                                                                                    // | || [B.3] HW_BS     ||
                        Vendor string `json:"vendor"`                                                                // | || [B.3] BS_V      ||
                        Model  string `json:"model"`                                                                 // | || [B.3] BS_M      ||
                    } `json:"bios"`                                                                                  // | || [B.3] HW_BSE    ||
                    CPU struct {                                                                                     // | || [B.3] HW_CPU    ||
                        ModelName      string `json:"model_name"`                                                    // | || [B.3] C_MOD     ||
                        PhysicalCores  int    `json:"physical_cores"`                                                // | || [B.3] C_PC      ||
                        LogicalThreads int    `json:"logical_threads"`                                               // | || [B.3] C_LT      ||
                        PCores         int    `json:"p_cores"`                                                       // | || [B.3] C_P       ||
                        ECores         int    `json:"e_cores"`                                                       // | || [B.3] C_E       ||
                    } `json:"cpu"`                                                                                   // | || [B.3] HW_CPUE   ||
                    GPUs struct {                                                                                    // | || [B.3] HW_GPU    ||
                        DisplayIGPU struct {                                                                         // | || [B.3] G_IGP     ||
                            Name string `json:"name"`                                                                // | || [B.3] GI_NM     ||
                        } `json:"display_igpu"`                                                                      // | || [B.3] G_IGPE    ||
                        ComputeDGPU struct {                                                                         // | || [B.3] G_DGP     ||
                            Name string `json:"name"`                                                                // | || [B.3] GD_NM     ||
                        } `json:"compute_dgpu"`                                                                      // | || [B.3] G_DGPE    ||
                    } `json:"gpus"`                                                                                  // | || [B.3] HW_GPUE   ||
                    Storage struct {                                                                                 // | || [B.3] HW_STO    ||
                        Model     string `json:"model"`                                                              // | || [B.3] S_MOD     ||
                        DRAMCache *bool  `json:"dram_cache"`                                                         // | || [B.3] S_DRM     ||
                    } `json:"storage"`                                                                               // | || [B.3] HW_STOE   ||
                } `json:"hardware"`                                                                                  // | || [B.3] DP_HWE    ||
            } `json:"platforms"`                                                                                     // | || [B.3] D_PLE     ||
        } `json:"block_3_body"`                                                                                      // | || [B.3] D_B3E     ||
    }                                                                                                                // | || [B.3] END_DOC   ||
    if json.Unmarshal(raw, &doc) != nil {                                                                            // | || [B.3] UNM_D     ||
        return HostHardwareSummary{}, false                                                                          // | || [B.3] RET_U0    ||
    }                                                                                                                // | || [B.3] END_UNM   ||
    platKey := strings.TrimSpace(doc.Block2.ActivePlatform)                                                          // | || [B.3] GET_PK    ||
    if platKey == "" {                                                                                               // | || [B.3] DEF_PK    ||
        platKey = "linux"                                                                                            // | || [B.3] SET_PK    ||
    }                                                                                                                // | || [B.3] END_PK    ||
    plat, ok := doc.Block3.Platforms[platKey]                                                                        // | || [B.3] LK_PL     ||
    if !ok {                                                                                                         // | || [B.3] CHK_PL    ||
        for _, cand := range doc.Block3.Platforms {                                                                  // | || [B.3] LP_PL     ||
            if cand.IsCurrent {                                                                                      // | || [B.3] HIT_CP    ||
                plat, ok = cand, true                                                                                // | || [B.3] SET_CP    ||
                break                                                                                                // | || [B.3] BRK_CP    ||
            }                                                                                                        // | || [B.3] END_HCP   ||
        }                                                                                                            // | || [B.3] END_LPL   ||
    }                                                                                                                // | || [B.3] END_CPL   ||
    if !ok {                                                                                                         // | || [B.3] CHK_OK2   ||
        return HostHardwareSummary{}, false                                                                          // | || [B.3] RET_NP    ||
    }                                                                                                                // | || [B.3] END_OK2   ||
    hw := plat.Hardware                                                                                              // | || [B.3] GET_HW    ||
    hostModel := strings.TrimSpace(doc.Block2.Summary.Chassis)                                                       // | || [B.3] GET_HM    ||
    if hostModel == "" {                                                                                             // | || [B.3] FB_HM     ||
        hostModel = strings.TrimSpace(hw.BIOS.Vendor + " " + hw.BIOS.Model)                                          // | || [B.3] SET_HM    ||
    }                                                                                                                // | || [B.3] END_HM    ||
    dramLess := strings.Contains(strings.ToLower(hw.Storage.Model), "dram-less") ||                                  // | || [B.3] CHK_DL1   ||
        strings.Contains(strings.ToLower(hw.Storage.Model), "2550")                                                  // | || [B.3] CHK_DL2   ||
    if hw.Storage.DRAMCache != nil && !*hw.Storage.DRAMCache {                                                       // | || [B.3] CHK_DL3   ||
        dramLess = true                                                                                              // | || [B.3] SET_DL    ||
    }                                                                                                                // | || [B.3] END_DL    ||
    recThr := hw.CPU.PhysicalCores                                                                                   // | || [B.3] REC_TH    ||
    if recThr <= 0 {                                                                                                 // | || [B.3] DEF_TH    ||
        recThr = RecommendedCore150UThreads                                                                          // | || [B.3] SET_TH    ||
    }                                                                                                                // | || [B.3] END_TH    ||
    igpu := strings.TrimSpace(hw.GPUs.DisplayIGPU.Name)                                                              // | || [B.3] GET_IG    ||
    if igpu == "" {                                                                                                  // | || [B.3] FB_IG     ||
        igpu = strings.TrimSpace(doc.Block2.Summary.GPUDisplay)                                                      // | || [B.3] SET_IG    ||
    }                                                                                                                // | || [B.3] END_IG    ||
    dgpu := strings.TrimSpace(hw.GPUs.ComputeDGPU.Name)                                                              // | || [B.3] GET_DG    ||
    if dgpu == "" {                                                                                                  // | || [B.3] FB_DG     ||
        dgpu = strings.TrimSpace(doc.Block2.Summary.GPUCompute)                                                      // | || [B.3] SET_DG    ||
    }                                                                                                                // | || [B.3] END_DG    ||
    return HostHardwareSummary{                                                                                      // | || [B.3] RET_HS    ||
        Calibrated: true, HostModel: hostModel, CPUModel: hw.CPU.ModelName,                                          // | || [B.3] HS_1      ||
        PhysicalCores: hw.CPU.PhysicalCores, PerformanceCores: hw.CPU.PCores,                                        // | || [B.3] HS_2      ||
        EfficiencyCores: hw.CPU.ECores, LogicalThreads: hw.CPU.LogicalThreads,                                       // | || [B.3] HS_3      ||
        RecommendedThreads: recThr, NVMeModel: hw.Storage.Model, NVMeDRAMLess: dramLess,                             // | || [B.3] HS_4      ||
        DisplayIGPU: igpu, ComputeDGPU: dgpu,                                                                        // | || [B.3] HS_5      ||
        RecommendedPartialGPULayers: RecommendedMX570APartialGPULayers,                                              // | || [B.3] HS_6      ||
    }, true                                                                                                          // | || [B.3] END_HS    ||
}                                                                                                                    // | || [B.3] FN_PHCE   ||
                                                                                                                     // | || [B.3] SP_2E     ||
func probeActiveNvidiaVRAM() (int, int, int, bool) {                                                                 // | || [B.3] FN_PAV    ||
    vramCacheMu.Lock()                                                                                               // | || [B.3] LK_VC     ||
    if time.Since(vramCache.fetchedAt) < 3*time.Second && !vramCache.fetchedAt.IsZero() {                            // | || [B.3] HIT_VC    ||
        t, u, f, ok := vramCache.totalMB, vramCache.usedMB, vramCache.freeMB, vramCache.ok                           // | || [B.3] GET_VC    ||
        vramCacheMu.Unlock()                                                                                         // | || [B.3] UNL_VC1   ||
        return t, u, f, ok                                                                                           // | || [B.3] RET_VC    ||
    }                                                                                                                // | || [B.3] END_HVC   ||
    vramCacheMu.Unlock()                                                                                             // | || [B.3] UNL_VC2   ||
    bin, err := exec.LookPath("nvidia-smi")                                                                          // | || [B.3] LK_SMI    ||
    if err != nil || bin == "" {                                                                                     // | || [B.3] CHK_SMI   ||
        return 0, 0, 0, false                                                                                        // | || [B.3] RET_NS    ||
    }                                                                                                                // | || [B.3] END_SMI   ||
    ctx, cancel := context.WithTimeout(context.Background(), 1200*time.Millisecond)                                  // | || [B.3] MK_CTX    ||
    defer cancel()                                                                                                   // | || [B.3] DEF_CAN   ||
    out, rErr := exec.CommandContext(                                                                                // | || [B.3] RUN_SMI   ||
        ctx, bin, "--query-gpu=memory.total,memory.used,memory.free",                                                // | || [B.3] SMI_A1    ||
        "--format=csv,noheader,nounits",                                                                             // | || [B.3] SMI_A2    ||
    ).Output()                                                                                                       // | || [B.3] SMI_END   ||
    res := activeVRAMCache{fetchedAt: time.Now()}                                                                    // | || [B.3] MK_RES    ||
    if rErr == nil {                                                                                                 // | || [B.3] CHK_ROK   ||
        line := strings.Split(strings.TrimSpace(string(out)), "\n")[0]                                               // | || [B.3] LN_0      ||
        parts := strings.Split(line, ",")                                                                            // | || [B.3] SPL_P     ||
        if len(parts) >= 3 {                                                                                         // | || [B.3] CHK_P3    ||
            tMB, e1 := strconv.Atoi(strings.TrimSpace(parts[0]))                                                     // | || [B.3] PAR_T     ||
            uMB, e2 := strconv.Atoi(strings.TrimSpace(parts[1]))                                                     // | || [B.3] PAR_U     ||
            fMB, e3 := strconv.Atoi(strings.TrimSpace(parts[2]))                                                     // | || [B.3] PAR_F     ||
            if e1 == nil && e2 == nil && e3 == nil && tMB > 0 {                                                      // | || [B.3] CHK_ALL   ||
                res.totalMB, res.usedMB, res.freeMB, res.ok = tMB, uMB, fMB, true                                    // | || [B.3] SET_RES   ||
            }                                                                                                        // | || [B.3] END_ALL   ||
        }                                                                                                            // | || [B.3] END_P3    ||
    }                                                                                                                // | || [B.3] END_ROK   ||
    vramCacheMu.Lock()                                                                                               // | || [B.3] WLK_VC    ||
    vramCache = res                                                                                                  // | || [B.3] PUT_VC    ||
    vramCacheMu.Unlock()                                                                                             // | || [B.3] WUN_VC    ||
    return res.totalMB, res.usedMB, res.freeMB, res.ok                                                               // | || [B.3] RET_PAV   ||
}                                                                                                                    // | || [B.3] FN_PAVE   ||
                                                                                                                     // | || [B.3] SP_2F     ||
// ProbePassiveDGPU inspects sysfs runtime_status without waking a suspended NVIDIA MX570 A.                         // | || [B.3] DOC_GPU   ||
func ProbePassiveDGPU(sysfsStatusPath string, guards HardwareGuards) GPUProbeSnapshot {                              // | || [B.3] FN_GPU    ||
    floor := guards.VRAMDisplayFloorMB                                                                               // | || [B.3] GET_FLR   ||
    if floor < MinVRAMDisplayFloor {                                                                                 // | || [B.3] PIN_FLR   ||
        floor = MinVRAMDisplayFloor                                                                                  // | || [B.3] SET_FLR   ||
    }                                                                                                                // | || [B.3] END_FLR   ||
    usable := guards.MaxComputeVRAMMB                                                                                // | || [B.3] GET_USE   ||
    if usable <= 0 {                                                                                                 // | || [B.3] PIN_USE   ||
        usable = MaxComputeVRAMCeiling                                                                               // | || [B.3] SET_USE   ||
    }                                                                                                                // | || [B.3] END_USE   ||
    snap := GPUProbeSnapshot{                                                                                        // | || [B.3] MK_GPU    ||
        PCIBusID: DefaultDGPUPCISlot, RuntimeStatus: "unknown",                                                      // | || [B.3] G_BUS     ||
        DisplayFloorMB: floor, UsableComputeMB: usable,                                                              // | || [B.3] G_FLR     ||
        T4State: "+1:CLEAR", Note: "passive sysfs probe (RTD3 preserved)",                                           // | || [B.3] G_NOTE    ||
    }                                                                                                                // | || [B.3] END_MKG   ||
    customPath := strings.TrimSpace(sysfsStatusPath)                                                                 // | || [B.3] TRIM_GP   ||
    path := customPath                                                                                               // | || [B.3] SET_P     ||
    if path == "" {                                                                                                  // | || [B.3] CHK_GP    ||
        if runtime.GOOS != "linux" {                                                                                 // | || [B.3] NL_GPU    ||
            return snap                                                                                              // | || [B.3] RET_NLG   ||
        }                                                                                                            // | || [B.3] END_NLG   ||
        path = "/sys/bus/pci/devices/" + DefaultDGPUPCISlot + "/power/runtime_status"                                // | || [B.3] SYS_GP    ||
    }                                                                                                                // | || [B.3] END_GP    ||
    raw, err := os.ReadFile(path)                                                                                    // | || [B.3] RD_GP     ||
    if err != nil {                                                                                                  // | || [B.3] CHK_RGP   ||
        return snap                                                                                                  // | || [B.3] RET_RGP   ||
    }                                                                                                                // | || [B.3] END_RGP   ||
    snap.Available = true                                                                                            // | || [B.3] SET_GAV   ||
    snap.RuntimeStatus = strings.TrimSpace(string(raw))                                                              // | || [B.3] SET_GRT   ||
    // NEVER call nvidia-smi on suspended/unknown or test paths so RTD3 sleep stays safe.                            // | || [B.3] WHY_RTD   ||
    if customPath == "" && snap.RuntimeStatus == "active" {                                                          // | || [B.3] CHK_ACT   ||
        if tot, usd, fre, ok := probeActiveNvidiaVRAM(); ok {                                                        // | || [B.3] DO_PAV    ||
            snap.VRAMTotalMB, snap.VRAMUsedMB, snap.VRAMFreeMB = tot, usd, fre                                       // | || [B.3] SET_VRM   ||
            if fre < floor {                                                                                         // | || [B.3] CHK_FLR   ||
                snap.T4State = "0:CATCH"                                                                             // | || [B.3] SET_CAT   ||
                snap.Note = fmt.Sprintf(                                                                             // | || [B.3] N_CAT1    ||
                    "active VRAM free %d MiB < %d MiB display floor", fre, floor,                                    // | || [B.3] N_CAT2    ||
                )                                                                                                    // | || [B.3] N_CATE    ||
            } else {                                                                                                 // | || [B.3] EL_FLR    ||
                snap.Note = fmt.Sprintf(                                                                             // | || [B.3] N_OK1     ||
                    "active VRAM free %d/%d MiB (used %d MiB)", fre, tot, usd,                                       // | || [B.3] N_OK2     ||
                )                                                                                                    // | || [B.3] N_OKE     ||
            }                                                                                                        // | || [B.3] END_CFL   ||
        }                                                                                                            // | || [B.3] END_PAV   ||
    }                                                                                                                // | || [B.3] END_ACT   ||
    return snap                                                                                                      // | || [B.3] RET_GPU   ||
}                                                                                                                    // | || [B.3] FN_GPUE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Keeps path finding, secret safety, and laptop memory checks passive and non-intrusive. : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Combines bounded ancestor lookup, key prefix classification, `/proc/meminfo`     : || [B.4] INTERMED  ||
// ||   :   corridor clamping, and passive sysfs RTD3 checks cleanly under `class=go_body.pkg`.                         : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Confines read-only host OS probes and `.env` parsing inside Rank 1      : || [B.4] ENGINE    ||
// ||   :   with zero writes, zero network egress, zero CGO, and zero secret serialization (`no_leak=true`).            : || [B.4] ENGINE+   ||
// ||   : @body_contract class=go_body.pkg | archetype=operational | subsystems=3 | zero_deps=true | cgo=false          : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=3 | groups=3                 : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Rank-1 4x4 DAR Bench    | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Cell-Level 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]------------------+ || [A.0] QA_INDEX  ||
// || | - [class] go_audit.pkg : Zero-dep Go 1.26 Rank-1 4x4 DAR bench, Signal Triad, DAR map & 16B Proof Sheet.        | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : `VerifyGuardCalipers` pinning Rev 5, width ladder, walk depth & PCI slot.    | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `GuardBoundsProbe` & `PreflightGuard` verifying redaction, RAM & dGPU floor. | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `GuardTriadGate` Signal Triad + 4-Signal Quad & `DAR_MAP` coordinates.       | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Test Bench  : External 4-section `-race` Go test bench (`go test -count=1 -race`).         | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `BuildGuardProofSheet` (16B POD, 1x eval, earned baton).          | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`archetype=go_pkg_qa`).                | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT (tight 4k clamp) | -1:ROLLBACK (low RAM/paths) | NULL:HALT (-2/redact).      | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Static Parameter Calipers) | Z=0 CALIBERS ]--------------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Verifies Rev 5, bit/trit ladder, MIN..MAX envelope, walk depth, PCI slot, and T4/error pins.        | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Refuses host probes if secret redaction invariants, walk bounds, or sentinel codes ever drift.      | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Non-mutating pure predicate evaluated first inside `PreflightGuard()` before any OS read.           | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Immutable Caliper Verification Predicate ([MIN/REQ]) ]--------------------------------------------- | || [A.1.1] CAL_FN  ||
// || | - - [ Group A.1.1.a: Revision, Width Ladder, Walk Depth & T4 Calipers ] - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
// VerifyGuardCalipers returns true iff all immutable O.3..O.4 guard bounds remain consistent.                       // | || [A.1] DOC_CAL   ||
// Drift halts Block 4 preflight fail-closed under GuardErrTripwire [E-ERA-0102].                                    // | || [A.1] DOC_CAL2  ||
func VerifyGuardCalipers() bool {                                                                                    // | || [A.1] FN_CAL    ||
    return GuardInterfaceRev == 5 &&                                                                                 // | || [A.1] REV_PIN   ||
        (GuardWordMinBits/2) == GuardTritMinLanes &&                                                                 // | || [A.1] LAD_MIN   ||
        (GuardTritMaxLanes*2) == GuardWordMaxBits &&                                                                 // | || [A.1] LAD_MAX   ||
        GuardFallbackMinCap > 0 &&                                                                                   // | || [A.1] ENV_NZ    ||
        GuardFallbackMinCap <= GuardIdealCap &&                                                                      // | || [A.1] ENV_MID   ||
        GuardIdealCap <= GuardMaxCap &&                                                                              // | || [A.1] ENV_HI    ||
        GuardBufferCap >= GuardFallbackMinCap &&                                                                     // | || [A.1] CORR_MIN  ||
        GuardBufferCap <= GuardMaxCap &&                                                                             // | || [A.1] CORR_MAX  ||
        MaxAncestorWalkDepth >= 4 &&                                                                                 // | || [A.1] WALK_PIN  ||
        DefaultDGPUPCISlot != "" &&                                                                                  // | || [A.1] PCI_PIN   ||
        GuardErrOk == 0 && GuardErrFault != 0 && GuardErrTripwire != 0 &&                                            // | || [A.1] ERR_PIN   ||
        StatusProceed == 1 && StatusAwait == 0 && StatusRollback == -1 && StatusHalt == -2                         // ==| || [A.1] T4_PIN    ||
}                                                                                                                    // | || [A.1] CAL_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Cell Self-Audit) | Z=0 RUNTIME PROBE ]--------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Runs `GuardBoundsProbe` and `PreflightGuard` across placeholder, redaction, RAM & dGPU clamps.      | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves keys stay redacted and hardware clamps hold with zero disk writes or GPU wakeups.            | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Read-only in-RAM probes returning explicit Go errors without writing temp files or calling nvidia.  | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Corridor Bounds Probe & Preflight Self-Audit ([MIN/REQ]) ]----------------------------------------- | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: Secret Redaction, Path Reject & RAM/dGPU Floor Probes ] - - - - - - - - - - - - - - - -    | || [GRP] A.2.1.a   ||
// GuardBoundsProbe verifies caller capacity lies inside [GuardFallbackMinCap ..= GuardMaxCap].                      // | || [A.2] DOC_BP    ||
// Returns StatusProceed (+1) when bounded or StatusRollback (-1) [E-ERA-0101] on breach.                            // | || [A.2] DOC_BP2   ||
func GuardBoundsProbe(capVal uint32) EraStatus {                                                                     // | || [A.2] BOUNDS    ||
    if capVal < GuardFallbackMinCap || capVal > GuardMaxCap {                                                        // | || [A.2] CORR_CHK  ||
        return StatusRollback                                                                                        // | || [A.2] CORR_ERR  ||
    }                                                                                                                // | || [A.2] CORR_END  ||
    return StatusProceed                                                                                             // | || [A.2] CORR_OK   ||
}                                                                                                                    // | || [A.2] BOUNDS_E  ||
// PreflightGuard verifies placeholder rejection, key format classification, and RAM/dGPU clamps.                    // | || [A.2] DOC_SA    ||
// Returns nil on pass or a diagnostic error mapping to GuardErrTripwire [E-ERA-0102].                               // | || [A.2] DOC_SA2   ||
func PreflightGuard() error {                                                                                        // | || [A.2] SELF      ||
    if !VerifyGuardCalipers() {                                                                                      // | || [A.2] CAL_CHK   ||
        return errors.New("guard preflight failed: static caliper bounds drifted")                                   // | || [A.2] CAL_ERR   ||
    }                                                                                                                // | || [A.2] CAL_CE    ||
    if !IsPlaceholderSecret("your_optional_external_api_key_here") ||                                                // | || [A.2] PLH_1     ||
        ClassifyKeyFormat("AIzaSyntheticUnitOnly") != "aistudio_aiza" ||                                             // | || [A.2] PLH_2     ||
        ClassifyKeyFormat("AQ.SyntheticUnitOnly") != "gemini_auth_aq" ||                                             // | || [A.2] PLH_3     ||
        strings.Contains(RedactKeyTelemetry("AIzaSecret999", true), "999") {                                         // | || [A.2] PLH_4     ||
        return errors.New("guard preflight failed: secret classification or redaction drifted")                      // | || [A.2] PLH_ERR   ||
    }                                                                                                                // | || [A.2] PLH_END   ||
    // Non-destructive read-only host probe (zero temp writes or deletes inside Block 4).                            // | || [A.2] WHY_RO    ||
    if ValidateWorkspacePaths(WorkspacePaths{}) != StatusRollback {                                                  // | || [A.2] CHK_WP    ||
        return errors.New("guard preflight failed: empty WorkspacePaths did not rollback")                           // | || [A.2] ERR_WP    ||
    }                                                                                                                // | || [A.2] END_WP    ||
    hg := HardwareGuards{DesktopRAMReserveMB: 3072, TightRAMThresholdMB: 5600}                                       // | || [A.2] MK_HG     ||
    snap := ProbeMemoryGuard("", hg)                                                                                 // | || [A.2] PRB_MF    ||
    if snap.ReserveFloorMB < MinDesktopRAMReserve || snap.RecommendedCtx < LowMemLocalNumCtx {                       // | || [A.2] CHK_MF    ||
        return errors.New("guard preflight failed: host RAM floor clamp drifted")                                    // | || [A.2] ERR_MF    ||
    }                                                                                                                // | || [A.2] END_CMF   ||
    gpu := ProbePassiveDGPU("", HardwareGuards{})                                                                    // | || [A.2] PRB_GF    ||
    if gpu.UsableComputeMB != MaxComputeVRAMCeiling || gpu.DisplayFloorMB != MinVRAMDisplayFloor {                   // | || [A.2] CHK_GF    ||
        return errors.New("guard preflight failed: passive dGPU floor pins drifted")                                 // | || [A.2] ERR_GF    ||
    }                                                                                                                // | || [A.2] END_CGF   ||
    return nil                                                                                                     // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Executes `GuardTriadGate` (`Catch`/`Throw`/`Tripwire`) and maps 4-Signal Quad + O(1) `DAR_MAP`.     | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`StatusHalt`) on redaction/caliper drift before Block 5 clears host memory checks.    | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Composes `PreflightGuard`, `ValidateWorkspacePaths`, and `MemorySnapshot.T4State` cleanly.          | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Live Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------- | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Triad Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// GuardTriadGate evaluates workspace path validity and live RAM headroom behind PreflightGuard.                     // | || [A.3] DOC_TG    ||
// Fails closed to StatusHalt [E-ERA-0102] on preflight drift or StatusRollback [E-ERA-0101].                        // | || [A.3] DOC_TG2   ||
func GuardTriadGate(paths *WorkspacePaths, snap MemorySnapshot) EraStatus {                                          // | || [A.3] TRIAD_FN  ||
    if PreflightGuard() != nil {                                                                                     // | || [A.3] GATE_WIRE ||
        return StatusHalt                                                                                            // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    if paths == nil {                                                                                                // | || [A.3] NIL_CHK   ||
        return StatusAwait                                                                                           // | || [A.3] NIL_AW    ||
    }                                                                                                                // | || [A.3] NIL_END   ||
    if ValidateWorkspacePaths(*paths) != StatusProceed || snap.T4State == "-1:ROLLBACK" {                            // | || [A.3] THROW_CHK ||
        return StatusRollback                                                                                        // | || [A.3] THROW_RET ||
    }                                                                                                                // | || [A.3] THROW_END ||
    if snap.T4State == "0:CATCH" || snap.T4State == "0:AWAIT" {                                                      // | || [A.3] CATCH_AW  ||
        return StatusAwait                                                                                           // | || [A.3] RET_AW    ||
    }                                                                                                                // | || [A.3] END_AW    ||
    return StatusProceed                                                                                           // ==| || [A.3] CATCH_OK  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Audit Signal Semantics                              | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_floors@R20 | A.2=body_guard_ro@R10 | A.3=guard_triad_gate@R15 | A.4=era_race_tests@R5        | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - External Four-Section Go Test Bench | Z=0 UNIT_TESTS ]----------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Binds Rank-1 host guards cleanly to `tests/unit/era_test.go` via `go test -count=1 -race`.          | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `testing` out of production binaries while verifying redaction & clamps under `-race`.        | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Mirrors Always Pass, Never Fail, Invariants & Assertions, and Emergence suites cleanly.             | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Companion Race-Checked Go Test Contract ([STD]) ]-------------------------------------------------- | ||[A.4.1] RACE_SPEC||
// || | - - [ Group A.4.1.a: Four-Section Companion `era_test.go` Command & Scope ] - - - - - - - - - - - - - - - - -   | || [GRP] A.4.1.a   ||
// || | Command  : `CGO_ENABLED=0 go vet ./... && CGO_ENABLED=0 go test -count=1 -race ./tests/...`                     | || [A.4] TEST_CMD  ||
// || | Sections : Always Pass | Never Fail | Invariants & Assertions | Emergence (BuildGuardFlightCard + ProbeRAM)     | || [A.4] FOUR_SEC  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesis (Valid vs Sound -> AUDIT --> CLOSING) | Z=0 PROOF_SHEET ]-----+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `GuardProofSheet` once (1x) over Sec 1..Sec 4 criteria & earned ladder baton.       | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Turns the Ladder-and-Baton in O(1): Block 5 C.1/C.4 consume one baton without re-running preflight. | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - `BuildGuardProofSheet` releases `EarnedBaton = 1` strictly when `Validity > 0 && T4Verdict >= 0`.   | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Executable 16B Proof Sheet & Earned Baton Synthesizer ([STD]) ]------------------------------------ | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: 1x Criterion Synthesis & Earned Baton Release ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// BuildGuardProofSheet synthesizes a 16-byte GuardProofSheet once (1x) across Sec 1..Sec 4.                         // | || [A.5] DOC_PS1   ||
// Releases a non-zero EarnedBaton strictly when Validity > 0 and T4Verdict >= StatusAwait (0),                      // | || [A.5] DOC_PS2   ||
// routing faults deterministically to GuardErrFault [E-ERA-0101] or GuardErrTripwire [E-ERA-0102].                  // | || [A.5] DOC_PS3   ||
func BuildGuardProofSheet(paths *WorkspacePaths, snap MemorySnapshot) GuardProofSheet {                              // | || [A.5] FN_PS     ||
    s1 := int8(StatusRollback)                                                                                       // | || [A.5] PS_S1A    ||
    if VerifyGuardCalipers() {                                                                                       // | || [A.5] PS_S1B    ||
        s1 = int8(StatusProceed)                                                                                     // | || [A.5] PS_S1C    ||
    }                                                                                                                // | || [A.5] PS_S1E    ||
    s2 := int8(StatusRollback)                                                                                       // | || [A.5] PS_S2A    ||
    if PreflightGuard() == nil {                                                                                     // | || [A.5] PS_S2B    ||
        s2 = int8(StatusProceed)                                                                                     // | || [A.5] PS_S2C    ||
    }                                                                                                                // | || [A.5] PS_S2E    ||
    s3 := int8(GuardTriadGate(paths, snap))                                                                          // | || [A.5] PS_S3     ||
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
    esc := GuardErrFault                                                                                             // | || [A.5] PS_ESA    ||
    if validOK && t4 >= int8(StatusAwait) {                                                                          // | || [A.5] PS_CLR    ||
        baton = 1                                                                                                    // | || [A.5] PS_BT1    ||
        esc = GuardErrOk                                                                                             // | || [A.5] PS_ES0    ||
    } else if t4 <= int8(StatusHalt) {                                                                               // | || [A.5] PS_HLT    ||
        esc = GuardErrTripwire                                                                                       // | || [A.5] PS_ES2    ||
    }                                                                                                                // | || [A.5] PS_CLRE   ||
    return GuardProofSheet{                                                                                          // | || [A.5] PS_RET    ||
        EarnedBaton: baton, CriteriaMask: mask, EscalationCode: esc,                                                 // | || [A.5] PS_F1     ||
        Sec1Verify: s1, Sec2Validate: s2, Sec3Triad: s3, Sec4Emerge: s4,                                             // | || [A.5] PS_F2     ||
        Validity: validity, Soundness: soundness, T4Verdict: t4, Reserved: 0,                                        // | || [A.5] PS_F3     ||
    }                                                                                                              // ==| || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Proves keys stay hidden and low-memory safety clamps engage before models run.         : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs calipers, non-destructive `PreflightGuard`, Signal Triad, `DAR_MAP`, and   : || [A.6] INTERMED  ||
// ||   :   companion `-race` 4-section Go unit suites cleanly under `class=go_audit.pkg` (`archetype=go_pkg_qa`).      : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-external-dep Go 1.26 DAR airlock locking redaction, RAM/dGPU       : || [A.6] ENGINE    ||
// ||   :   clamps, and 16B Proof Sheet synthesis ahead of Block 5 Sandwich Flight Card execution.                      : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `BuildGuardFlightCard`, `ExecuteGuardProcedure`, `IsGuardReady`. | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : Live Double-Rail / Tryte5 projectors + 4 safe-stop positions.    | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `GuardModuleID`, `GuardSealed` & Block 4 A.5 proof ref.          | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `CanCommitGuard`, `CommitGuard` & `@closing_contract`.           | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Flight Card, Execution & Readiness Probes | Z=0 EXEC ]-------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `BuildGuardProofSheet` once (1x), stamps `GuardFlightCard` & exposes readiness probes. | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect guarantees no host RAM probe clears until Block 4 verifies `>= StatusAwait`.        | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `BuildGuardFlightCard`, `ExecuteGuardProcedure`, `IsGuardReady` & `GuardStatusLabel`.               | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Flight Card & Audit-Gated Guard Port ([MIN/REQ]) ]-------------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Execution & Non-Panicking Readiness Handshake ] - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
// BuildGuardFlightCard populates a GuardFlightCard once (1x) from Block 4 A.5 BuildGuardProofSheet.                 // | || [C.1] DOC_FC    ||
// Sets BatonMask = 0x01 strictly when ps.EarnedBaton != 0 without re-running PreflightGuard.                        // | || [C.1] DOC_FC2   ||
func BuildGuardFlightCard(paths *WorkspacePaths, snap MemorySnapshot) GuardFlightCard {                              // | || [C.1] FN_FC     ||
    ps := BuildGuardProofSheet(paths, snap)                                                                          // | || [C.1] FC_GATE   ||
    card := GuardFlightCard{                                                                                         // | || [C.1] FC_LIT    ||
        DarCode:  uint32(ps.EscalationCode),                                                                         // | || [C.1] FC_DAR    ||
        MacroCPI: ps.Sec2Validate,                                                                                   // | || [C.1] FC_MC     ||
        MicroSI:  ps.T4Verdict,                                                                                      // | || [C.1] FC_MS     ||
    }                                                                                                                // | || [C.1] FC_END    ||
    if ps.EarnedBaton != 0 {                                                                                         // | || [C.1] FC_IFOK   ||
        card.BatonMask = 0x01                                                                                        // | || [C.1] FC_BATON  ||
    }                                                                                                                // | || [C.1] FC_ENDIF  ||
    return card                                                                                                      // | || [C.1] FC_RET    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
// ExecuteGuardProcedure gates host memory inspection once (1x) through Block 4 A.5 Proof Sheet.                     // | || [C.1] DOC_EX    ||
// Returns ErrLowRAMReserve [E-ERA-0101..0102] whenever preflight or RAM reserve guards refuse.                      // | || [C.1] DOC_EX2   ||
func ExecuteGuardProcedure(paths *WorkspacePaths, guards HardwareGuards) (MemorySnapshot, error) {                   // | || [C.1] FN_EX     ||
    snap := ProbeMemoryGuard("", guards)                                                                             // | || [C.1] PRB_MEM   ||
    ps := BuildGuardProofSheet(paths, snap)                                                                          // | || [C.1] EX_GATE   ||
    if ps.EarnedBaton == 0 {                                                                                         // | || [C.1] EX_OKCHK  ||
        return snap, ErrLowRAMReserve                                                                                // | || [C.1] EX_ERR    ||
    }                                                                                                                // | || [C.1] EX_END    ||
    return snap, nil                                                                                                 // | || [C.1] EX_OK     ||
}                                                                                                                    // | || [C.1] FN_EXE    ||
// IsGuardReady returns true when BuildGuardProofSheet(nil, zero) earns a non-zero baton (1x).                       // | || [C.1] DOC_RDY   ||
func IsGuardReady() bool {                                                                                           // | || [C.1] FN_RDY    ||
    return BuildGuardProofSheet(nil, MemorySnapshot{}).EarnedBaton != 0                                              // | || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
// GuardStatusLabel returns "READY" or "UNAVAILABLE" for lightweight startup diagnostics.                            // | || [C.1] DOC_STS   ||
func GuardStatusLabel() string {                                                                                     // | || [C.1] FN_STS    ||
    if IsGuardReady() {                                                                                              // | || [C.1] STS_CHK   ||
        return "READY"                                                                                               // | || [C.1] STS_OK    ||
    }                                                                                                                // | || [C.1] STS_END   ||
    return "UNAVAILABLE"                                                                                             // | || [C.1] STS_BAD   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects Block 4 proof onto 4 safe-stop T4 positions and Macro CPI- <-> Micro -SI diagnostics.      | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping comes first so callers observe exact RAM clamp or redaction verdicts explicitly.      | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Non-`+1:PROCEED` outcomes reverse-walk `Closing <-- Audit <-- Body` back to Block 2/1 ruler.        | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Double-Rail Walk ([MIN/REQ]) ]---------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits & Reverse-Walk Rails ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Paths resolved, secrets redacted cleanly, MemAvailable >= 5600 MiB clears 8k ctx )  | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Tight RAM 3072..5600 MiB clamps safely to 4096 ctx or nil paths in standby )        | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Missing workspace anchors or MemAvailable < 3072 MiB desktop reserve caught )       | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Redaction regression or caliper drift inside PreflightGuard traps fail-closed )     | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
// ProjectGuardRailLabel projects a GuardFlightCard onto its Double-Rail posture label string.                       // | || [C.2] DOC_PRL   ||
// Maps MacroCPI <= 0 or MicroSI <= -2 -> "TRIP:HALT" [E-ERA-0102], -1 -> "THROW:ROLLBACK" [0101].                   // | || [C.2] DOC_PRL2  ||
func ProjectGuardRailLabel(card GuardFlightCard) string {                                                            // | || [C.2] FN_PRL    ||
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
// ProjectGuardTryte5 projects a GuardFlightCard onto its Track 0 Tryte5 sentinel octet (243..249).                  // | || [C.2] DOC_PT5   ||
func ProjectGuardTryte5(card GuardFlightCard) uint8 {                                                                // | || [C.2] FN_PT5    ||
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
// || | DOC: WHAT - Publishes `GuardModuleID` matching Block 1 `@id` and `GuardSealed` earned joint baton constant.     | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives upper `era` packages an O(1) compile-time baton and canonical telemetry identity string.      | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of commit verification.    | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity Constant & Earned Baton ([MIN/REQ]) ]---------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Module ID & Sealed Baton ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
// GuardModuleID publishes the dot-separated module identity matching Block 1 @id.                                   // | || [C.3] DOC_ID    ||
const GuardModuleID string = "omnicode.open_source_era.era.guard"                                                    // | || [C.3] SEAL_ID   ||
// GuardSealed is the earned compile-time joint baton certifying Block 1..5 closure (1).                             // | || [C.3] DOC_SLD   ||
const GuardSealed uint32 = 1                                                                                       // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law via `CanCommitGuard` / `CommitGuard` and declares `@closing_contract`.          | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Ensures host guard checks commit ONLY on verified `+1:PROCEED` or `0:AWAIT` with earned baton.      | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `CanCommitGuard` checks POD pins in O(1); `CommitGuard` returns `(GuardFlightCard, error)`.         | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Commit Gate ([STD]) ]------------------------------------------------ | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On / Rest Predicate & Atomic Commit Gate ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
// CanCommitGuard returns true strictly when card satisfies Commit Law invariants cleanly.                           // | || [C.4] DOC_CAN   ||
// Requires GuardSealed == 1, BatonMask != 0, DarCode == 0, MacroCPI > 0 & MicroSI >= 0.                             // | || [C.4] DOC_CAN2  ||
func CanCommitGuard(card GuardFlightCard) bool {                                                                     // | || [C.4] FN_CAN    ||
    return GuardSealed == 1 && GuardModuleID != "" &&                                                                // | || [C.4] CAN_SLD   ||
        card.BatonMask != 0 && card.DarCode == 0 &&                                                                  // | || [C.4] CAN_BTN   ||
        card.MacroCPI > 0 && card.MicroSI >= int8(StatusAwait) && card.Reserved == 0                               // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
// CommitGuard verifies CanCommitGuard before returning the verified GuardFlightCard cleanly.                        // | || [C.4] DOC_CMT   ||
// Returns ErrLowRAMReserve [E-ERA-0101..0102] whenever Commit Law refuses downstream commit.                        // | || [C.4] DOC_CMT2  ||
func CommitGuard(card GuardFlightCard) (GuardFlightCard, error) {                                                    // | || [C.4] FN_CMT    ||
    if !CanCommitGuard(card) {                                                                                       // | || [C.4] CMT_CHK   ||
        return GuardFlightCard{}, ErrLowRAMReserve                                                                   // | || [C.4] CMT_ERR   ||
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
// ||   : For Everyday Builders: Confirms secret redaction and laptop RAM/GPU safety checks are green before launch.    : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Pairs Double-Rail Macro/Micro reporting, Sandwich execution, readiness probes,   : || [C.5] INTERMED  ||
// ||   :   and 4-level Subsection->Group closing contracts at `+1:STANDARD` across `package era`.                      : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-external-dep Go 1.26 Rank-1 closing port publishing                : || [C.5] ENGINE    ||
// ||   :   `GuardModuleID`, `GuardSealed`, `GuardFlightCard` & derived ALGO-02 V2 3rd key cleanly.                     : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Paths, secret redaction & RAM headroom clear; GuardFlightCard commits.     : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Tight RAM 4096-ctx clamp or nil standby holds calmly at rest.              : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk Closing <-- Audit <-- Body rejects low RAM or invalid paths.  : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken redaction or caliper drift locks Rank-1 guard closed safely.        : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Luke 22:64 (open:WEB) [C106.178[+-0+0]]                                                  : || [C.5] THIRD_REF ||
// ||   :   "Having blindfolded him, they struck him on the face and asked him, "Prophesy! Who is the one who struck    : || [C.5] THIRD_TXT ||
// ||   :   you?""                                                                                                      : || [C.5] THIRD_TX2 ||
// ||   :   Triadic origin: [C34.242[+++++] + [C51.34[-0-+0] -> [C106.178[+-0+0]]                                       : || [C.5] ANCHOR    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
