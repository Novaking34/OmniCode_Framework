// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | TRACK 7 PDF PIPELINE CLI ENTRYPOINT    | [Z:+1] METADATA || [Z:+1] METADATA ||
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
// || | @file          <TRACK 7>/publishing/pdf_pipeline/cmd/pdf_pipeline/main.go                                       | || [M.1] FILE      ||
// || | @id            omnicode.track7.publishing.pdf_pipeline.cli                                                      | || [M.2] ID        ||
// || | @group         track7.publishing.pdf_pipeline                                                                   | || [M.2] GROUP     ||
// || | @layer         Track 7 Layer 2 (Rank 2) - Sovereign PDF Manual Generator CLI Conductor                          | || [M.2] LAYER     ||
// || | @archetype     go_cmd | operational | std_only | zero_deps | cgo_disabled | tier_1_working                      | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ go_cli_conductor ] | Option A 143+1 LF = 144 B | Go 1.26                              | || [M.2] ONTOLOGY  ||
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
// || | @system        OmniCode Track 7 Sovereign Multi-Volume PDF Publishing Pipeline (`pdf_pipeline`)                 | || [M.4] SYSTEM    ||
// || | @role          Expose Testable CLI Flags (--output-dir, --volume, --chapter, --dry-run, --status, --self-test)  | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rank 2 Publishing CLI Entrypoint)                 | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Go 1.26 stdlib-only | CGO_ENABLED=0 | static_binary                                  | || [M.5] PROFILE   ||
// || | @scale         O(1) flag parsing & Sandwich-Effect preflight gating `internal/driver` execution                 | || [M.5] SCALE     ||
// || | @format        go_cli_conductor                                                                                 | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> Option A 143+1 LF = 144 B                                 | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=16 | IDEAL=64 | MAX=256                                                     | || [EXT] ENVELOPE  ||
// || | @tags          domain:cli class:go_metadata.cmd schema_tier:standard zero_deps:true                             | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: os.Args + internal/driver | out: stdout + docs/notebooklm + POSIX 0/1/2 exit codes           | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; 4-level Sub->Group).     | || [M.6] INVAR 1   ||
// || |                2. Single-line `main()` delegates to `ExecuteCmd(os.Args[1:], os.Stdout)` behind Block 4 gate.   | || [M.6] INVAR 2   ||
// || |                3. Preserves all legacy Python manual-exporter flags plus --dry-run, --html-only & --self-test.  | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 1 Corinthians 4:14                                                                             : || [Z:-1] KJV (0)  ||
// ||   :   "I write not these things to shame you, but as my beloved sons I warn you."                                 : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Jeremiah 46:14                                                                                 : || [Z:-1] WEB (+1) ||
// ||   :   "Declare you in Egypt, and publish in Migdol, and publish in Memphis and in Tahpanhes: say you, Stand..."   : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C117.16[--0+0]] (1 Corinthians 4:14) | [C82.133[00++0]] (Jeremiah 46:14) dual-witness         : || [Z:-1] ANCHOR   ||
// ||   : @principle     Clear CLI switches publish manuals transparently with honest status checks before output runs  : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:3920b2209bc539cb55039f17:023648001bda188bafc1667ec932c0f3d7f76d8f61c568a4      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Provides one clean Go CLI (`pdf_pipeline`) to inspect, test, dry-run, or build       : || [M.8] HUMAN     ||
// ||   :     multi-volume OmniCode manuals and NotebookLM chapter PDFs without needing Python.                         : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Parses flags via isolated `flag.NewFlagSet` and routes through `ExecuteCmd` so : || [M.8] INTERMED  ||
// ||   :     every CLI branch returns deterministic POSIX `0`/`1`/`2` exit codes testable in memory.                   : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Sandwich-Effect `go_cmd` entrypoint uniting Block 4 `CmdProofSheet`   : || [M.8] ENGINE    ||
// ||   :     with `internal/driver` across `make pdf-status`, `make pdf-manual`, and `build_notebooklm_pdf.sh`.        : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=go_metadata.cmd | modules=10 | tags=24 | seal=V2 | no_leak=true                  : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, CLI conductor contract & V2 witness locked; yielding Static Hemisphere X to Block 2.                : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | PDF Pipeline CLI Intake & Types   | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Main/Doc | O.2 Stdlib | O.3 Exit Pins | O.4 CLI PODs | O.5 Model | O.6 Gate     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Go CLI Conductor Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]----------+ || [REQ] O.0 INDEX ||
// || | - [class]  go_opening.cmd : Zero-dep Go 1.26 CLI conductor binary (`cmd/pdf_pipeline/main.go`).                 | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Main Package & Doc : Package doc comment + `package main` inside Block 2 (zero orphans).   | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Stdlib Firewall    : Strictly Go stdlib (`errors`, `flag`, `fmt`, `io`, `os`) + `driver`.  | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] CLI & Exit Pins    : Rev 5, deterministic POSIX exit codes (`0`/`1`/`2`) & timeout bounds. | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     CLI Card & Proof   : `CmdStatus`, `CmdFlags`, `CmdFlightCard` & 16B `CmdProofSheet` POD.   | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate: Everyday/Intermediate/Systems model + verified `@intake_posture`.     | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Main Package Declaration & GoDoc | Z=0 THRESHOLD ]-----------------------------------------------------+ || [O.1] PKG_DOC   ||
// || | DOC: WHAT - Declares `package main` with CLI GoDoc cleanly inside Block 2 (zero active preamble before Block 2).| || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps CLI entrypoints (`cmd/*/main.go`) cleanly separated from Block 1 metadata & Block 5 `main()`. | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses 4-space Option A framing (`0` hard tabs) and pure `//` GoDoc comments before right rails.      | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Executable Package Header ([MIN/REQ]) ]------------------------------------------------------------ | || [O.1.1] MAIN_PKG||
// || | - - [ Group O.1.1.a: Main Package GoDoc & Identifier ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
// Command pdf_pipeline builds OmniCode multi-volume manuals, NotebookLM chapters, and manifests                     // | || [O.1] DOC_1     ||
// strictly in zero-dep Go 1.26 with testable flag parsing, offline self-tests & POSIX exit codes.                   // | || [O.1] DOC_2     ||
package main                                                                                                         // | || [O.1] PKG_MAIN  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-CGO & Zero-External-Dep CLI Import Firewall | Z=0 FIREWALL ]--------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Imports strictly Go stdlib CLI primitives plus internal `driver` package.                           | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates third-party CLI frameworks and Python scripts so binaries build fast and offline.        | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - `io.Writer` injection keeps all CLI output deterministic and testable without grabbing `os.Stdout`. | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Library CLI Imports ([MIN/REQ]) ]--------------------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Stdlib-Only + Internal Driver Import List ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
import (                                                                                                             // | || [O.2] IMP_OPEN  ||
    "errors"                                                                                                         // | || [O.2] IMP_ERR   ||
    "flag"                                                                                                           // | || [O.2] IMP_FLAG  ||
    "fmt"                                                                                                            // | || [O.2] IMP_FMT   ||
    "io"                                                                                                             // | || [O.2] IMP_IO    ||
    "os"                                                                                                             // | || [O.2] IMP_OS    ||
    "path/filepath"                                                                                                  // | || [O.2] IMP_PATH  ||
    "omnicode/track7/publishing/pdf_pipeline/internal/driver"                                                        // | || [O.2] IMP_DRV   ||
)                                                                                                                    // | || [O.2] IMP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable CLI Revision, Exit Codes & Bound Pins | Z=0 PINS ]-------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, POSIX exit codes (`0`/`0`/`1`/`2`) mapped 1:1 to T4 verdicts, and timeout bounds.      | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Makes shell scripts, `Makefile` targets & CI gates read CLI exit status without fragile string grep.| || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Verified statically by `VerifyCmdCalipers()` inside Block 4 before any CLI command runs.            | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ABI Revision, Exit Codes & Timeout Limits ([MIN/REQ]) ]-------------------------------------------- | || [O.3.1] CONSTS  ||
// || | - - [ Group O.3.1.a: CLI Exit Map & Limit Pins ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
// CmdInterfaceRev locks the canonical OmniCode CLI ABI revision (Rev 5).                                            // | || [O.3] DOC_REV   ||
const CmdInterfaceRev uint32 = 5                                                                                   // ==| || [PIN] REV=5     ||
// CmdExitProceed is the POSIX exit code for +1:PROCEED (0).                                                         // | || [O.3] DOC_EP    ||
const CmdExitProceed int = 0                                                                                       // ==| || [EXIT] PROCEED  ||
// CmdExitAwait is the POSIX exit code for clean 0:AWAIT / dry-run / status rest (0).                                // | || [O.3] DOC_EA    ||
const CmdExitAwait int = 0                                                                                           // | || [EXIT] AWAIT    ||
// CmdExitRollback is the POSIX exit code for -1:ROLLBACK argument/validation failure (1).                           // | || [O.3] DOC_ER    ||
const CmdExitRollback int = 1                                                                                        // | || [EXIT] ROLLBACK ||
// CmdExitHalt is the POSIX exit code for NULL:HALT internal preflight tripwire (2).                                 // | || [O.3] DOC_EH    ||
const CmdExitHalt int = 2                                                                                            // | || [EXIT] HALT     ||
// CmdMinTimeoutSec is the minimum allowed per-PDF subprocess timeout flag value (10s).                              // | || [O.3] DOC_MIN   ||
const CmdMinTimeoutSec uint32 = 10                                                                                   // | || [PIN] MIN=10    ||
// CmdDefaultTimeoutSec is the default balanced workstation timeout (180s).                                          // | || [O.3] DOC_DEF   ||
const CmdDefaultTimeoutSec uint32 = 180                                                                              // | || [DFLT] DEF=180  ||
// CmdMaxTimeoutSec is the inclusive upper bound preventing runaway Chrome processes (900s).                         // | || [O.3] DOC_MAX   ||
const CmdMaxTimeoutSec uint32 = 900                                                                                // ==| || [PIN] MAX=900   ||
// CmdErrOk marks a clean zero-error Track 7 CLI diagnostic code (0).                                                // | || [O.3] DOC_E0    ||
const CmdErrOk uint16 = 0                                                                                            // | || [ERR] OK=0      ||
// CmdErrFault marks a recoverable CLI flag or runtime fault [E-LANG-0302] (1).                                      // | || [O.3] DOC_E1    ||
const CmdErrFault uint16 = 1                                                                                         // | || [ERR] FAULT=1   ||
// CmdErrTripwire marks a fail-closed CLI preflight tripwire halt [E-LANG-0304] (2).                                 // | || [O.3] DOC_E2    ||
const CmdErrTripwire uint16 = 2                                                                                    // ==| || [ERR] TRIP=2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: CLI Quad-State Status, Flag Record & Flight Card | Z=0 ONTOLOGY ]--------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `CmdStatus`, `CmdFlags`, `CmdFlightCard`, 16B `CmdProofSheet` & `ErrCmdFault` sentinel.     | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps parsed CLI flags explicit value types instead of mutating package-global `flag.CommandLine`.  | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `CmdFlags` flows cleanly from Block 3 parser -> Block 4 triad gate -> Block 5 `ExecuteCmd`.         | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: CLI T4 Enum, Parsed Flags & Flight Card ([STD]) ]-------------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: Value-Typed CLI Ontology ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
// CmdStatus models the four OmniCode T4 states (+1, 0, -1, -2/NULL) for CLI execution.                              // | || [O.4] DOC_ST    ||
type CmdStatus int8                                                                                                  // | || [O.4] ST_DEF    ||
const (                                                                                                              // | || [O.4] ST_OPEN   ||
    // CmdProceed (+1:PROCEED) indicates flags and execution cleared cleanly.                                        // | || [O.4] ST_D1     ||
    CmdProceed CmdStatus = 1                                                                                       // ==| || [+1] PROCEED    ||
    // CmdAwait (0:AWAIT) indicates dry-run / status-only pause at rest.                                             // | || [O.4] ST_D2     ||
    CmdAwait CmdStatus = 0                                                                                           // | || [0] AWAIT       ||
    // CmdRollback (-1:ROLLBACK) indicates invalid flags or rejected input caught.                                   // | || [O.4] ST_D3     ||
    CmdRollback CmdStatus = -1                                                                                       // | || [-1] ROLLBACK   ||
    // CmdHalt (NULL:HALT) indicates broken CLI preflight invariant fail-closed (-2).                                // | || [O.4] ST_D4     ||
    CmdHalt CmdStatus = -2                                                                                           // | || [NULL] HALT     ||
)                                                                                                                    // | || [O.4] ST_END    ||
// CmdFlags holds parsed non-global CLI options in a plain value struct.                                             // | || [O.4] DOC_FLG   ||
type CmdFlags struct {                                                                                               // | || [O.4] FLG_DEF   ||
    RepoRoot      string                                                                                             // | || [POD] REPO_RT   ||
    OutputDir     string                                                                                             // | || [POD] OUT_DIR   ||
    VolumeFilter  string                                                                                             // | || [POD] VOL_FLT   ||
    ChapterFilter string                                                                                             // | || [POD] CH_FLT    ||
    NoVolumes     bool                                                                                               // | || [POD] NO_VOLS   ||
    NoMaster      bool                                                                                               // | || [POD] NO_MSTR   ||
    HTMLOnly      bool                                                                                               // | || [POD] HTML_ONLY ||
    DryRun        bool                                                                                               // | || [POD] DRY_RUN   ||
    StatusOnly    bool                                                                                               // | || [POD] STS_ONLY  ||
    SelfTest      bool                                                                                               // | || [POD] SELF_TST  ||
    TimeoutSec    uint32                                                                                             // | || [POD] TIMEOUT   ||
}                                                                                                                    // | || [POD] END_FLG   ||
// CmdFlightCard captures Block 5 CLI execution telemetry & POSIX exit mapping.                                      // | || [O.4] DOC_FC    ||
type CmdFlightCard struct {                                                                                          // | || [O.4] FC_DEF    ||
    Flags    CmdFlags                                                                                                // | || [POD] FLAGS     ||
    ExitCode int                                                                                                     // | || [POD] EXIT      ||
    MacroCPI int8                                                                                                    // | || [POD] MACRO     ||
    MicroSI  int8                                                                                                    // | || [POD] MICRO     ||
}                                                                                                                  // ==| || [POD] END_FC    ||
// CmdProofSheet is a 16-byte value POD sealing Block 4 CLI criteria & earned ladder baton.                          // | || [O.4] DOC_PS1   ||
type CmdProofSheet struct {                                                                                          // | || [O.4] PS_DEF    ||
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
// ErrCmdFault marks a CLI flag parse or validation error without panicking.                                         // | || [O.4] DOC_ERR   ||
var ErrCmdFault = errors.New("pdf_pipeline cli validation failed")                                                   // | || [O.4] ERR_VAR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Sets clear command options, safe limits & exit codes before building any manual PDF.   : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Isolates `package main`, stdlib imports, exit constants, and value-typed flags   : || [O.5] INTERMED  ||
// ||   :   inside Block 2 so Block 3 parses flags cleanly without mutating global `os.Args` or `flag.CommandLine`.     : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-external-dep Go 1.26 CLI conductor intake (`CGO_ENABLED=0`,        : || [O.5] ENGINE    ||
// ||   :   `io.Writer` testable) unifying legacy PDF exporter flags with `--status`, `--dry-run`, `--html-only` & QA.  : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=go_opening.cmd | wx_safe=true | zero_deps=true | cgo=false | python=false               : || [O.6] POSTURE   ||
// ||   : @intake_posture+ egress=false | read_only=false | no_leak=true | audience=tri                                 : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ schema_tier=standard | subsections=4 | groups=4                                              : || [O.6] POSTURE++ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | PDF Pipeline CLI Flag Parsing & Dispatch  | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] ParseCmdFlags | [B.2] Normalize | [B.3] RunProtocol | [B.4] WHY & Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] go_body.cmd : Pure flag-set parsing, normalization & writer-injected CLI dispatch (zero `os.Exit`).   | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   ParseCmdFlags     : Non-global `flag.NewFlagSet` parser using `ContinueOnError` + Discard.   | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> NormalizeCmdFlags : Resolves repo/output defaults & clamps timeout corridor bounds cleanly.  | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   RunCmdProtocol    : Delegates validated `CmdFlags` to `driver.RunPipeline` over `io.Writer`. | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Audience WHY  : Pure CLI Body free of `func main()`, `os.Exit`, and `func Test*()`.      | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Isolated Flag-Set Parser | Z=0 FLAG_PARSE ]---------------------------------------------------+ || [B.1] PARSE     ||
// || | DOC: WHAT - Parses `args []string` with an isolated `flag.NewFlagSet` (`ContinueOnError`, `io.Discard`).        | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Never touches global `flag.CommandLine` or calls `os.Exit`, keeping CLI tests 100% `-race`-safe.    | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Supports all legacy Python flags plus `--repo-root`, `--html-only`, `--dry-run`, `--status`, QA.    | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Non-Global FlagSet Parser ([MIN/REQ]) ]------------------------------------------------------------ | || [B.1.1] PARSE_FN||
// || | - - [ Group B.1.1.a: Safe CLI Argument Parser ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
// ParseCmdFlags parses pdf_pipeline CLI arguments without mutating global flag state or exiting.                    // | || [B.1] DOC_PF    ||
//   Parameters: args - raw CLI argument slice (typically os.Args[1:]).                                              // | || [B.1] DOC_PF2   ||
//   Returns: (CmdFlags, nil) on clean parse, or (zero, err) on unknown or malformed flags.                          // | || [B.1] DOC_PF3   ||
//   Invariants: Isolated flag.NewFlagSet(ContinueOnError) with io.Discard; 100% -race-safe.                         // | || [B.1] DOC_PF4   ||
//   DAR: [E-LANG-0302 | Tryte5 244/0xF4 Rollback] mapped to CmdExitRollback (1).                                    // | || [B.1] DOC_PF5   ||
func ParseCmdFlags(args []string) (CmdFlags, error) {                                                                // | || [B.1] FN_PF     ||
    fs := flag.NewFlagSet("pdf_pipeline", flag.ContinueOnError)                                                      // | || [B.1] FS_NEW    ||
    fs.SetOutput(io.Discard)                                                                                         // | || [B.1] FS_OUT    ||
    repoRoot := fs.String("repo-root", "", "repository root path (auto-detected when omitted)")                      // | || [B.1] FLG_REPO  ||
    outDir := fs.String("output-dir", "", "target directory for generated manuals")                                  // | || [B.1] FLG_OUT   ||
    volFilter := fs.String("volume", "", "optional volume ID or slug filter")                                        // | || [B.1] FLG_VOL   ||
    chFilter := fs.String("chapter", "", "optional chapter ID or slug filter")                                       // | || [B.1] FLG_CH    ||
    noVols := fs.Bool("no-volumes", false, "skip track-by-track volume PDF assembly")                                // | || [B.1] FLG_NOV   ||
    noMaster := fs.Bool("no-master", false, "skip unified master omnibus PDF assembly")                              // | || [B.1] FLG_NOM   ||
    htmlOnly := fs.Bool("html-only", false, "write HTML chapters and manifests without Chrome")                      // | || [B.1] FLG_HTML  ||
    dryRun := fs.Bool("dry-run", false, "probe catalog and tools without writing artifacts")                         // | || [B.1] FLG_DRY   ||
    statusOnly := fs.Bool("status", false, "report catalog counts and tool availability only")                       // | || [B.1] FLG_STS   ||
    selfTest := fs.Bool("self-test", false, "run isolated temp-repo quarantine and HTML self-test")                  // | || [B.1] FLG_SELF  ||
    timeoutSec := fs.Uint("timeout", uint(CmdDefaultTimeoutSec), "per-PDF timeout in seconds")                       // | || [B.1] FLG_TO    ||
    if err := fs.Parse(args); err != nil {                                                                           // | || [B.1] FS_PARSE  ||
        return CmdFlags{}, err                                                                                       // | || [B.1] FS_ERR    ||
    }                                                                                                                // | || [B.1] FS_END    ||
    return CmdFlags{                                                                                                 // | || [B.1] PF_RET    ||
        RepoRoot: *repoRoot, OutputDir: *outDir, VolumeFilter: *volFilter, ChapterFilter: *chFilter,                 // | || [B.1] PF_F1     ||
        NoVolumes: *noVols, NoMaster: *noMaster, HTMLOnly: *htmlOnly, DryRun: *dryRun,                               // | || [B.1] PF_F2     ||
        StatusOnly: *statusOnly, SelfTest: *selfTest, TimeoutSec: uint32(*timeoutSec),                               // | || [B.1] PF_F3     ||
    }, nil                                                                                                           // | || [B.1] PF_END    ||
}                                                                                                                    // | || [B.1] FN_PFE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Flag Normalization, Repo Resolution & Corridor Guard | Z=0 NORMALIZE ]----------------------+ || [B.2] NORMALIZE ||
// || | DOC: WHAT - Resolves default repo/output paths, fills zero timeouts, and guards `[10..900s]` bounds.            | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps invocation relocatable from any working directory across local PC and cloud containers.       | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Walks upward from `os.Getwd()` looking for `omnicode/Makefile` cleanly.                             | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Flag Defaulting & Timeout Corridor Guard ([MIN/REQ]) ]--------------------------------------------- | || [B.2.1] NORM_FN ||
// || | - - [ Group B.2.1.a: Value Normalization & Bounds Check ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
// ResolveDefaultRepoRoot locates the OmniCode workspace root by walking upward from cwd cleanly.                    // | || [B.2] DOC_RR    ||
//   Parameters: none (inspects os.Getwd() ancestor chain).                                                          // | || [B.2] DOC_RR2   ||
//   Returns: absolute workspace root path (falls back to cwd if sentinel not found).                                // | || [B.2] DOC_RR3   ||
//   Invariants: Strictly read-only directory probe; never panics.                                                   // | || [B.2] DOC_RR4   ||
//   DAR: Falls back safely to "." when os.Getwd() is unavailable.                                                   // | || [B.2] DOC_RR5   ||
func ResolveDefaultRepoRoot() string {                                                                               // | || [B.2] FN_RR     ||
    cwd, err := os.Getwd()                                                                                           // | || [B.2] RR_CWD    ||
    if err != nil {                                                                                                  // | || [B.2] RR_ERR    ||
        return "."                                                                                                   // | || [B.2] RR_DOT    ||
    }                                                                                                                // | || [B.2] RR_EE     ||
    cur := cwd                                                                                                       // | || [B.2] RR_CUR    ||
    for i := 0; i < 8; i++ {                                                                                         // | || [B.2] RR_LP     ||
        if _, sErr := os.Stat(filepath.Join(cur, "omnicode", "Makefile")); sErr == nil {                             // | || [B.2] RR_HIT    ||
            return cur                                                                                               // | || [B.2] RR_RET    ||
        }                                                                                                            // | || [B.2] RR_HE     ||
        parent := filepath.Dir(cur)                                                                                  // | || [B.2] RR_PAR    ||
        if parent == cur {                                                                                           // | || [B.2] RR_TOP    ||
            break                                                                                                    // | || [B.2] RR_BRK    ||
        }                                                                                                            // | || [B.2] RR_TE     ||
        cur = parent                                                                                                 // | || [B.2] RR_ADV    ||
    }                                                                                                                // | || [B.2] RR_LPE    ||
    return cwd                                                                                                       // | || [B.2] RR_FALL   ||
}                                                                                                                    // | || [B.2] FN_RRE    ||
// NormalizeCmdFlags fills unset TimeoutSec, RepoRoot, and OutputDir values cleanly.                                 // | || [B.2] DOC_NC    ||
//   Parameters: cfg - parsed CmdFlags value struct.                                                                 // | || [B.2] DOC_NC2   ||
//   Returns: CmdFlags with default timeout and resolved workspace paths populated.                                  // | || [B.2] DOC_NC3   ||
//   Invariants: Pure value transform; never mutates global state.                                                   // | || [B.2] DOC_NC4   ||
//   DAR: [W-LANG-0303 | Tryte5 245/0xF5 Await] preserves clean default posture.                                     // | || [B.2] DOC_NC5   ||
func NormalizeCmdFlags(cfg CmdFlags) CmdFlags {                                                                      // | || [B.2] FN_NC     ||
    if cfg.TimeoutSec == 0 {                                                                                         // | || [B.2] TO_ZERO   ||
        cfg.TimeoutSec = CmdDefaultTimeoutSec                                                                        // | || [B.2] TO_DEF    ||
    }                                                                                                                // | || [B.2] TO_END    ||
    if cfg.RepoRoot == "" {                                                                                          // | || [B.2] RR_ZERO   ||
        cfg.RepoRoot = ResolveDefaultRepoRoot()                                                                      // | || [B.2] RR_DEF    ||
    }                                                                                                                // | || [B.2] RR_END    ||
    if cfg.OutputDir == "" {                                                                                         // | || [B.2] OD_ZERO   ||
        cfg.OutputDir = filepath.Join(cfg.RepoRoot, "docs", "notebooklm")                                            // | || [B.2] OD_DEF    ||
    }                                                                                                                // | || [B.2] OD_END    ||
    return cfg                                                                                                       // | || [B.2] NC_RET    ||
}                                                                                                                    // | || [B.2] FN_NCE    ||
// ValidateCmdFlags verifies cfg.TimeoutSec lies inside [CmdMinTimeoutSec ..= CmdMaxTimeoutSec].                     // | || [B.2] DOC_VC    ||
//   Parameters: cfg - normalized CmdFlags value struct.                                                             // | || [B.2] DOC_VC2   ||
//   Returns: CmdProceed (+1) when bounded, or CmdRollback (-1) on timeout breach.                                   // | || [B.2] DOC_VC3   ||
//   Invariants: Pure O(1) bounds guard preventing runaway headless browser invocations.                             // | || [B.2] DOC_VC4   ||
//   DAR: [E-LANG-0302 | Tryte5 244/0xF4 Rollback] on timeout corridor violation.                                    // | || [B.2] DOC_VC5   ||
func ValidateCmdFlags(cfg CmdFlags) CmdStatus {                                                                      // | || [B.2] FN_VC     ||
    if cfg.TimeoutSec < CmdMinTimeoutSec || cfg.TimeoutSec > CmdMaxTimeoutSec {                                    // ==| || [B.2] VC_CHK    ||
        return CmdRollback                                                                                           // | || [B.2] VC_ERR    ||
    }                                                                                                                // | || [B.2] VC_END    ||
    return CmdProceed                                                                                                // | || [B.2] VC_OK     ||
}                                                                                                                    // | || [B.2] FN_VCE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Writer-Injected CLI Protocol Dispatcher | Z=0 DISPATCH ]--------------------------------------+ || [B.3] DISPATCH  ||
// || | DOC: WHAT - Converts validated `CmdFlags` to `driver.PipelineOptions` and runs `driver.RunPipeline`.            | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Injecting `io.Writer` lets Block 4 and external unit tests capture output in memory cleanly.        | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Maps `--dry-run`/`--status` to `CmdAwait`, clean execution to `CmdProceed`, and faults to Rollback. | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Testable CLI Protocol Runner ([MIN/REQ]) ]--------------------------------------------------------- | || [B.3.1] RUN_FN  ||
// || | - - [ Group B.3.1.a: Deterministic Driver Dispatch ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
// RunCmdProtocol executes the validated pdf_pipeline CLI workflow writing diagnostics to out.                       // | || [B.3] DOC_RC    ||
//   Parameters: cfg - normalized CmdFlags; out - io.Writer sink for status/error lines.                             // | || [B.3] DOC_RC2   ||
//   Returns: CmdProceed (+1), CmdAwait (0 dry-run/status), or CmdRollback (-1) on failure.                          // | || [B.3] DOC_RC3   ||
//   Invariants: Writer-injected and -race-safe; never touches os.Stdout or os.Exit directly.                        // | || [B.3] DOC_RC4   ||
//   DAR: [E-LANG-0302 | Tryte5 244/0xF4 Rollback] on invalid flags or driver error.                                 // | || [B.3] DOC_RC5   ||
func RunCmdProtocol(cfg CmdFlags, out io.Writer) CmdStatus {                                                         // | || [B.3] FN_RC     ||
    if ValidateCmdFlags(cfg) != CmdProceed {                                                                         // | || [B.3] RC_VAL    ||
        return CmdRollback                                                                                           // | || [B.3] RC_VERR   ||
    }                                                                                                                // | || [B.3] RC_VEND   ||
    opts := driver.PipelineOptions{                                                                                  // | || [B.3] RC_OPT    ||
        VersionTag: driver.DriverInterfaceRev, RepoRoot: cfg.RepoRoot, OutputDir: cfg.OutputDir,                     // | || [B.3] RC_O1     ||
        VolumeFilter: cfg.VolumeFilter, ChapterFilter: cfg.ChapterFilter, NoVolumes: cfg.NoVolumes,                  // | || [B.3] RC_O2     ||
        NoMaster: cfg.NoMaster, HTMLOnly: cfg.HTMLOnly, DryRun: cfg.DryRun,                                          // | || [B.3] RC_O3     ||
        StatusOnly: cfg.StatusOnly, SelfTest: cfg.SelfTest, TimeoutSec: int(cfg.TimeoutSec),                         // | || [B.3] RC_O4     ||
    }                                                                                                                // | || [B.3] RC_OE     ||
    if _, err := driver.RunPipeline(opts, out); err != nil {                                                         // | || [B.3] RC_RUN    ||
        if out != nil {                                                                                              // | || [B.3] RC_OCHK   ||
            _, _ = fmt.Fprintf(out, "[-] pdf_pipeline error: %v\n", err)                                             // | || [B.3] RC_PR     ||
        }                                                                                                            // | || [B.3] RC_OEND   ||
        return CmdRollback                                                                                           // | || [B.3] RC_RERR   ||
    }                                                                                                                // | || [B.3] RC_REND   ||
    if cfg.DryRun || cfg.StatusOnly {                                                                                // | || [B.3] RC_DRY    ||
        return CmdAwait                                                                                            // ==| || [B.3] RC_AWAIT  ||
    }                                                                                                                // | || [B.3] RC_DEND   ||
    return CmdProceed                                                                                              // ==| || [B.3] RC_OK     ||
}                                                                                                                    // | || [B.3] FN_RCE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Parses PDF manual options safely, detects repo paths, and previews dry-runs cleanly.   : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Keeps isolated `flag.NewFlagSet` parsing, corridor validation, and `io.Writer`   : || [B.4] INTERMED  ||
// ||   :   driver dispatch cleanly in Block 3 so Block 5 owns `func main()` and `os.Exit` exclusively.                 : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep, `-race`-safe Go 1.26 CLI Body separating pure flag/dispatch   : || [B.4] ENGINE    ||
// ||   :   logic from Block 4 preflight gates and Block 5 POSIX exit orchestration (`no_leak=true`).                   : || [B.4] ENGINE+   ||
// ||   : @body_contract class=go_body.cmd | archetype=operational | subsystems=3 | zero_deps=true | cgo=false          : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=3 | groups=3                 : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | PDF CLI DAR QA Bench    | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Go CLI 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]----------------------+ || [A.0] QA_INDEX  ||
// || | - [class] go_audit.cmd : Zero-dep Go 1.26 CLI conductor 4x4 DAR bench, Signal Triad, DAR map & 16B Proof Sheet. | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : `VerifyCmdCalipers` pinning Rev 5, exit codes & `[10..900s]` timeout bounds. | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `PreflightCmd` proving nominal flags pass AND invalid flags/limits rollback. | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `CmdTriadGate` Signal Triad + 4-Signal Quad & `DAR_MAP` fault coordinates.   | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Test Bench  : External 4-section `-race` suite (`go test -count=1 -race ./tests/...`).     | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `BuildCmdProofSheet` (16B POD, 1x eval, earned baton).            | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`archetype=go_cmd_qa`).                | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT (dry-run/status) | -1:ROLLBACK (bad flag/timeout) | NULL:HALT (preflight).   | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (CLI Exit & Timeout Calipers) | Z=0 CALIBERS ]------------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Verifies Rev 5, POSIX exit-code separation (`0`/`1`/`2`), timeout corridor & driver readiness.      | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents ambiguous exit codes or inverted timeout limits from reaching live CLI dispatch.           | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Non-mutating pure predicate evaluated first inside `PreflightCmd()` before any flag executes.       | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static CLI Caliper Predicate ([MIN/REQ]) ]--------------------------------------------------------- | || [A.1.1] CAL_FN  ||
// || | - - [ Group A.1.1.a: Exit Codes, Timeout Corridor & T4 Pins ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
// VerifyCmdCalipers returns true iff all immutable Block 2 CLI bounds remain consistent.                            // | || [A.1] DOC_CAL   ||
//   Parameters: none (inspects compile-time Block 2 O.3 CLI constants & driver calipers).                           // | || [A.1] DOC_CAL2  ||
//   Returns: true when Rev 5, POSIX exit codes, timeout bounds & T4 pins all hold.                                  // | || [A.1] DOC_CAL3  ||
//   Invariants: Pure non-mutating predicate executed first by PreflightCmd.                                         // | || [A.1] DOC_CAL4  ||
//   DAR: [E-LANG-0304 | Tryte5 243/0xF3 Halt] trips fail-closed on any caliper drift.                               // | || [A.1] DOC_CAL5  ||
func VerifyCmdCalipers() bool {                                                                                      // | || [A.1] FN_CAL    ||
    return CmdInterfaceRev == 5 &&                                                                                   // | || [A.1] REV_PIN   ||
        CmdExitProceed == 0 && CmdExitAwait == 0 && CmdExitRollback == 1 && CmdExitHalt == 2 &&                      // | || [A.1] EXIT_PIN  ||
        CmdMinTimeoutSec >= 10 && CmdMinTimeoutSec <= CmdDefaultTimeoutSec &&                                        // | || [A.1] LIM_LO    ||
        CmdDefaultTimeoutSec <= CmdMaxTimeoutSec && driver.VerifyDriverCalipers() &&                                 // | || [A.1] LIM_HI    ||
        CmdErrOk == 0 && CmdErrFault != 0 && CmdErrTripwire != 0 &&                                                  // | || [A.1] ERR_PIN   ||
        CmdProceed == 1 && CmdAwait == 0 && CmdRollback == -1 && CmdHalt == -2                                     // ==| || [A.1] T4_PIN    ||
}                                                                                                                    // | || [A.1] CAL_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive CLI Self-Audit) | Z=0 RUNTIME PROBE ]---------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Exercises `ParseCmdFlags` and `ValidateCmdFlags` on valid, dry-run, bad-flag & over-limit inputs.   | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves CLI parsing handles both nominal invocations and malformed flags without panicking or I/O.   | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Uses pure in-memory argument slices so `PreflightCmd()` stays O(1) and 100% read-only.              | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive CLI Preflight Probe ([MIN/REQ]) ]-------------------------------------------------- | || [A.2.1] PROBE   ||
// || | - - [ Group A.2.1.a: Nominal, Dry-Run & Fault Inversion Checks ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
// PreflightCmd runs non-destructive nominal and adversarial CLI flag checks in memory.                              // | || [A.2] DOC_SA    ||
//   Parameters: none (probes in-memory nominal, dry-run, bad-flag & over-limit slices).                             // | || [A.2] DOC_SA2   ||
//   Returns: nil on pass, or diagnostic error mapping to CmdErrTripwire.                                            // | || [A.2] DOC_SA3   ||
//   Invariants: Read-only, zero-I/O, 100% -race-safe preflight probe.                                               // | || [A.2] DOC_SA4   ||
//   DAR: [E-LANG-0304 | Tryte5 243/0xF3 Halt] on caliper or fault-inversion drift.                                  // | || [A.2] DOC_SA5   ||
func PreflightCmd() error {                                                                                          // | || [A.2] SELF      ||
    if !VerifyCmdCalipers() {                                                                                        // | || [A.2] CAL_CHK   ||
        return errors.New("cli preflight failed: static exit or timeout calipers drifted")                           // | || [A.2] CAL_ERR   ||
    }                                                                                                                // | || [A.2] CAL_CE    ||
    nom, err := ParseCmdFlags([]string{"-timeout=120", "-status"})                                                   // | || [A.2] PASS_NOM  ||
    dry, derr := ParseCmdFlags([]string{"-dry-run", "-html-only"})                                                   // | || [A.2] PASS_DRY  ||
    _, badErr := ParseCmdFlags([]string{"-unknown-flag"})                                                            // | || [A.2] FAIL_FLG  ||
    over := CmdFlags{TimeoutSec: CmdMaxTimeoutSec + 1}                                                               // | || [A.2] FAIL_LIM  ||
    if err != nil || derr != nil || badErr == nil || !nom.StatusOnly || !dry.DryRun ||                               // | || [A.2] SA_CHK1   ||
        ValidateCmdFlags(nom) != CmdProceed || ValidateCmdFlags(over) != CmdRollback {                               // | || [A.2] SA_CHK2   ||
        return errors.New("cli preflight failed: nominal or fault-inversion invariant drifted")                      // | || [A.2] SA_ERR    ||
    }                                                                                                                // | || [A.2] SA_CE     ||
    return nil                                                                                                     // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `CmdTriadGate` (`Catch`/`Throw`/`Tripwire`) and maps 4-Signal Quad + O(1) `DAR_MAP` pointers.  | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Halts fail-closed (`CmdHalt` -> exit `2`) if CLI self-audit fails before running user commands.     | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Composes `PreflightCmd`, `NormalizeCmdFlags`, and `ValidateCmdFlags` prior to Block 5 dispatch.     | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Live CLI Signal Triad Gate & DAR Coordinates ([STD]) ]--------------------------------------------- | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Triad Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// CmdTriadGate runs the live CLI Signal Triad returning Proceed, Await, Rollback, or Halt.                          // | || [A.3] DOC_TG    ||
//   Parameters: cfg - parsed CmdFlags record to gate ahead of Block 5 dispatch.                                     // | || [A.3] DOC_TG2   ||
//   Returns: CmdProceed (+1), CmdAwait (0), CmdRollback (-1), or CmdHalt (-2).                                      // | || [A.3] DOC_TG3   ||
//   Invariants: Runs PreflightCmd first and fails closed on any broken invariant.                                   // | || [A.3] DOC_TG4   ||
//   DAR: [E-LANG-0304 | Halt] on preflight fail; [E-LANG-0302 | Rollback] on bad timeout.                           // | || [A.3] DOC_TG5   ||
func CmdTriadGate(cfg CmdFlags) CmdStatus {                                                                          // | || [A.3] TRIAD_FN  ||
    if PreflightCmd() != nil {                                                                                       // | || [A.3] GATE_WIRE ||
        return CmdHalt                                                                                               // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    norm := NormalizeCmdFlags(cfg)                                                                                   // | || [A.3] NORM_CALL ||
    if ValidateCmdFlags(norm) != CmdProceed {                                                                        // | || [A.3] THROW_CHK ||
        return CmdRollback                                                                                           // | || [A.3] THROW_RET ||
    }                                                                                                                // | || [A.3] THROW_END ||
    if norm.DryRun || norm.StatusOnly {                                                                              // | || [A.3] CATCH_DRY ||
        return CmdAwait                                                                                              // | || [A.3] CATCH_AW  ||
    }                                                                                                                // | || [A.3] CATCH_END ||
    return CmdProceed                                                                                              // ==| || [A.3] CATCH_OK  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State CLI Signal Semantics                                | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_exits@R20 | A.2=body_parse@R10 | A.3=cmd_triad_gate@R15 | A.4=selftest_cli@R5                | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Companion Four-Section CLI Test Suite | Z=0 UNIT_TESTS ]--------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Binds this binary cleanly to `--self-test` and `tests/unit/pdf_pipeline_test.go` (`-race`).         | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Tests CLI flags, exit codes (`0`/`1`/`2`), and temp-repo rendering cleanly offline.                 | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Runs `go vet ./...`, `go test -count=1 -race ./tests/...`, and `go run ./cmd/pdf_pipeline`.         | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Companion Race-Checked CLI Test Contract ([STD]) ]------------------------------------------------- | ||[A.4.1] RACE_SPEC||
// || | - - [ Group A.4.1.a: Four-Section Companion Command ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.4.1.a   ||
// || | Command  : `go vet ./... && go test -count=1 -race ./tests/... && go run ./cmd/pdf_pipeline --self-test`        | || [A.4] TEST_CMD  ||
// || | Sections : Always Pass | Never Fail | Invariants & Assertions | Emergence (ExecuteCmd + CmdFlightCard)          | || [A.4] FOUR_SEC  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable CLI Proof Sheet Synthesis (Valid vs Sound -> AUDIT --> CLOSING) | Z=0 PROOF ]-------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `CmdProofSheet` once (1x) over Sec 1..Sec 4 CLI criteria & earned ladder baton.     | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Turns the Ladder-and-Baton in O(1): Block 5 C.1/C.4 read one earned baton without re-running QA.    | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - `BuildCmdProofSheet` releases `EarnedBaton = 1` strictly when `Validity > 0 && T4Verdict >= 0`.     | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Executable 16B CLI Proof Sheet & Earned Baton Synthesizer ([STD]) ]-------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: 1x CLI Criterion Synthesis & Earned Baton Release ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// BuildCmdProofSheet synthesizes a 16-byte CmdProofSheet once (1x) across Sec 1..Sec 4.                             // | || [A.5] DOC_PS1   ||
//   Parameters: cfg - normalized CmdFlags record evaluated through CmdTriadGate.                                    // | || [A.5] DOC_PS2   ||
//   Returns: 16B CmdProofSheet with non-zero EarnedBaton iff Validity > 0 && T4 >= 0.                               // | || [A.5] DOC_PS3   ||
//   Invariants: Single-pass O(1) Proof Sheet consumed once by Block 5 C.1/C.4.                                      // | || [A.5] DOC_PS4   ||
//   DAR: Maps faults to [E-LANG-0302 | Rollback] or [E-LANG-0304 | Halt] cleanly.                                   // | || [A.5] DOC_PS5   ||
func BuildCmdProofSheet(cfg CmdFlags) CmdProofSheet {                                                                // | || [A.5] FN_PS     ||
    s1 := int8(CmdRollback)                                                                                          // | || [A.5] PS_S1A    ||
    if VerifyCmdCalipers() {                                                                                         // | || [A.5] PS_S1B    ||
        s1 = int8(CmdProceed)                                                                                        // | || [A.5] PS_S1C    ||
    }                                                                                                                // | || [A.5] PS_S1E    ||
    s2 := int8(CmdRollback)                                                                                          // | || [A.5] PS_S2A    ||
    if PreflightCmd() == nil {                                                                                       // | || [A.5] PS_S2B    ||
        s2 = int8(CmdProceed)                                                                                        // | || [A.5] PS_S2C    ||
    }                                                                                                                // | || [A.5] PS_S2E    ||
    s3 := int8(CmdTriadGate(cfg))                                                                                    // | || [A.5] PS_S3     ||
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
    if s3 >= int8(CmdAwait) {                                                                                        // | || [A.5] PS_B3A    ||
        mask |= 0x0004                                                                                               // | || [A.5] PS_B3B    ||
    }                                                                                                                // | || [A.5] PS_B3E    ||
    if s4 > 0 {                                                                                                      // | || [A.5] PS_B4A    ||
        mask |= 0x0008                                                                                               // | || [A.5] PS_B4B    ||
    }                                                                                                                // | || [A.5] PS_B4E    ||
    validity := int8(CmdRollback)                                                                                    // | || [A.5] PS_VLA    ||
    if validOK {                                                                                                     // | || [A.5] PS_VLB    ||
        validity = int8(CmdProceed)                                                                                  // | || [A.5] PS_VLC    ||
    } else if t4 <= int8(CmdHalt) {                                                                                  // | || [A.5] PS_VLD    ||
        validity = int8(CmdHalt)                                                                                     // | || [A.5] PS_VLE    ||
    }                                                                                                                // | || [A.5] PS_VLF    ||
    soundness := int8(CmdRollback)                                                                                   // | || [A.5] PS_SDA    ||
    if validOK && s3 > 0 {                                                                                           // | || [A.5] PS_SDB    ||
        soundness = int8(CmdProceed)                                                                                 // | || [A.5] PS_SDC    ||
    } else if validOK && s3 == int8(CmdAwait) {                                                                      // | || [A.5] PS_SDD    ||
        soundness = int8(CmdAwait)                                                                                   // | || [A.5] PS_SDE    ||
    }                                                                                                                // | || [A.5] PS_SDF    ||
    var baton uint32                                                                                                 // | || [A.5] PS_BTA    ||
    esc := CmdErrFault                                                                                               // | || [A.5] PS_ESA    ||
    if validOK && t4 >= int8(CmdAwait) {                                                                             // | || [A.5] PS_CLR    ||
        baton = 1                                                                                                    // | || [A.5] PS_BT1    ||
        esc = CmdErrOk                                                                                               // | || [A.5] PS_ES0    ||
    } else if t4 <= int8(CmdHalt) {                                                                                  // | || [A.5] PS_HLT    ||
        esc = CmdErrTripwire                                                                                         // | || [A.5] PS_ES2    ||
    }                                                                                                                // | || [A.5] PS_CLRE   ||
    return CmdProofSheet{                                                                                            // | || [A.5] PS_RET    ||
        EarnedBaton: baton, CriteriaMask: mask, EscalationCode: esc,                                                 // | || [A.5] PS_F1     ||
        Sec1Verify: s1, Sec2Validate: s2, Sec3Triad: s3, Sec4Emerge: s4,                                             // | || [A.5] PS_F2     ||
        Validity: validity, Soundness: soundness, T4Verdict: t4, Reserved: 0,                                        // | || [A.5] PS_F3     ||
    }                                                                                                              // ==| || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Checks PDF flags, dry-runs, and bad inputs safely in memory before the tool runs.      : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs exit-code calipers, `PreflightCmd`, `CmdTriadGate`, `DAR_MAP`, and         : || [A.6] INTERMED  ||
// ||   :   companion `-race` CLI checks cleanly under `class=go_audit.cmd` (`archetype=go_cmd_qa`).                    : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-external-dep Go 1.26 CLI DAR airlock verifying flag bounds,        : || [A.6] ENGINE    ||
// ||   :   4-Signal Quad & 16B Valid/Sound Proof Sheet ahead of Block 5 `ExecuteCmd` & `func main()`.                  : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=go_audit.cmd | archetype=go_cmd_qa | domain=cli | subsystems=3                          : || [A.6] CONTRACT  ||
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
// || +---[ C.0: CLOSING INDEX (class=go_closing.cmd | role=cli_entrypoint | AUDIT --> CLOSING) | Z=0 T4 PORT ]---------+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]    [MIN/REQ] CLI Entry & Card : `BuildCmdFlightCard`, `ExecuteCmd`, `IsCmdReady` & `func main()`.| || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : Live Double-Rail / Tryte5 projectors + POSIX `0/0/1/2` exits.    | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Conductor Seal   : `CmdModuleID`, `CmdSealed` & Block 4 A.5 Proof Card reference.   | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `CanCommitCmd`, `CommitCmdExit` & `@closing_contract`.           | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect CLI Flight Card, ExecuteCmd & `func main()` | Z=0 EXEC ]-----------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `BuildCmdProofSheet` first, builds `CmdFlightCard`, runs `ExecuteCmd` & hosts `main()`.| || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeping `main()` a 1-line `os.Exit(ExecuteCmd(...))` wrapper makes the full CLI 100% unit-testable. | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Maps `CmdProceed`/`CmdAwait` -> `0`, `CmdRollback` -> `1`, and `CmdHalt` -> `2` deterministically.  | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live CLI Flight Card, Runner & OS Entrypoint ([MIN/REQ]) ]----------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich CLI Dispatch, Readiness & `func main()` ] - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
// BuildCmdFlightCard populates a CmdFlightCard once (1x) from Block 4 A.5 BuildCmdProofSheet.                       // | || [C.1] DOC_FC    ||
//   Parameters: cfg - parsed CmdFlags record.                                                                       // | || [C.1] DOC_FC2   ||
//   Returns: CmdFlightCard with deterministic POSIX ExitCode (0/0/1/2) & CPI-/SI rails.                             // | || [C.1] DOC_FC3   ||
//   Invariants: Evaluates BuildCmdProofSheet once (1x); zero duplicate preflight checks.                            // | || [C.1] DOC_FC4   ||
//   DAR: Maps [E-LANG-0302 | Rollback] -> exit 1; [E-LANG-0304 | Halt] -> exit 2.                                   // | || [C.1] DOC_FC5   ||
func BuildCmdFlightCard(cfg CmdFlags) CmdFlightCard {                                                                // | || [C.1] FN_FC     ||
    norm := NormalizeCmdFlags(cfg)                                                                                   // | || [C.1] FC_NORM   ||
    ps := BuildCmdProofSheet(norm)                                                                                   // | || [C.1] FC_GATE   ||
    exitCode := CmdExitHalt                                                                                          // | || [C.1] FC_EX0    ||
    if ps.T4Verdict == int8(CmdProceed) {                                                                            // | || [C.1] FC_EXP    ||
        exitCode = CmdExitProceed                                                                                    // | || [C.1] FC_EX1    ||
    } else if ps.T4Verdict == int8(CmdAwait) {                                                                       // | || [C.1] FC_EXA    ||
        exitCode = CmdExitAwait                                                                                      // | || [C.1] FC_EX2    ||
    } else if ps.T4Verdict == int8(CmdRollback) {                                                                    // | || [C.1] FC_EXR    ||
        exitCode = CmdExitRollback                                                                                   // | || [C.1] FC_EX3    ||
    }                                                                                                                // | || [C.1] FC_EXEND  ||
    return CmdFlightCard{                                                                                            // | || [C.1] FC_RET    ||
        Flags: norm, ExitCode: exitCode, MacroCPI: ps.Sec2Validate, MicroSI: ps.T4Verdict,                           // | || [C.1] FC_FIELDS ||
    }                                                                                                                // | || [C.1] FC_REND   ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
// ExecuteCmd parses args, gates once (1x) via BuildCmdFlightCard, runs Block 3 & returns exit.                      // | || [C.1] DOC_EX    ||
//   Parameters: args - raw CLI flags; out - io.Writer sink for command output.                                      // | || [C.1] DOC_EX2   ||
//   Returns: POSIX exit code 0 (Proceed/Await), 1 (Rollback), or 2 (Halt).                                          // | || [C.1] DOC_EX3   ||
//   Invariants: 100% testable in-process with zero os.Exit calls inside ExecuteCmd.                                 // | || [C.1] DOC_EX4   ||
//   DAR: [E-LANG-0302] -> exit 1; [E-LANG-0304] -> exit 2.                                                          // | || [C.1] DOC_EX5   ||
func ExecuteCmd(args []string, out io.Writer) int {                                                                  // | || [C.1] FN_EX     ||
    cfg, err := ParseCmdFlags(args)                                                                                  // | || [C.1] EX_PARSE  ||
    if err != nil {                                                                                                  // | || [C.1] EX_PCHK   ||
        if out != nil {                                                                                              // | || [C.1] EX_PO     ||
            _, _ = fmt.Fprintf(out, "[-] pdf_pipeline flag error: %v\n", err)                                        // | || [C.1] EX_PPR    ||
        }                                                                                                            // | || [C.1] EX_POE    ||
        return CmdExitRollback                                                                                       // | || [C.1] EX_PERR   ||
    }                                                                                                                // | || [C.1] EX_PEND   ||
    card := BuildCmdFlightCard(cfg)                                                                                  // | || [C.1] EX_CARD   ||
    if !CanCommitCmd(card) {                                                                                         // | || [C.1] EX_GCHK   ||
        return card.ExitCode                                                                                         // | || [C.1] EX_GERR   ||
    }                                                                                                                // | || [C.1] EX_GEND   ||
    if RunCmdProtocol(card.Flags, out) == CmdRollback {                                                              // | || [C.1] EX_RUN    ||
        return CmdExitRollback                                                                                       // | || [C.1] EX_RERR   ||
    }                                                                                                                // | || [C.1] EX_REND   ||
    return card.ExitCode                                                                                             // | || [C.1] EX_OK     ||
}                                                                                                                    // | || [C.1] FN_EXE    ||
// IsCmdReady returns true when BuildCmdProofSheet earns a non-zero baton (1x).                                      // | || [C.1] DOC_RDY   ||
//   Parameters: none (probes default CLI flags once).                                                               // | || [C.1] DOC_RDY2  ||
//   Returns: true when EarnedBaton != 0, else false.                                                                // | || [C.1] DOC_RDY3  ||
//   Invariants: Non-panicking, read-only O(1) readiness probe.                                                      // | || [C.1] DOC_RDY4  ||
//   DAR: Returns false on [E-LANG-0304 | Tryte5 243/0xF3 Halt] preflight failure.                                   // | || [C.1] DOC_RDY5  ||
func IsCmdReady() bool {                                                                                             // | || [C.1] FN_RDY    ||
    return BuildCmdProofSheet(CmdFlags{TimeoutSec: CmdDefaultTimeoutSec}).EarnedBaton != 0                           // | || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
// CmdStatusLabel returns "READY" or "UNAVAILABLE" for lightweight startup diagnostics.                              // | || [C.1] DOC_STS   ||
//   Parameters: none (delegates directly to IsCmdReady).                                                            // | || [C.1] DOC_STS2  ||
//   Returns: "READY" on earned baton, else "UNAVAILABLE".                                                           // | || [C.1] DOC_STS3  ||
//   Invariants: Pure status formatter with zero side effects.                                                       // | || [C.1] DOC_STS4  ||
//   DAR: Emits "UNAVAILABLE" whenever [E-LANG-0304 | Halt] trips.                                                   // | || [C.1] DOC_STS5  ||
func CmdStatusLabel() string {                                                                                       // | || [C.1] FN_STS    ||
    if IsCmdReady() {                                                                                                // | || [C.1] STS_CHK   ||
        return "READY"                                                                                               // | || [C.1] STS_OK    ||
    }                                                                                                                // | || [C.1] STS_END   ||
    return "UNAVAILABLE"                                                                                             // | || [C.1] STS_BAD   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// main delegates directly to ExecuteCmd so OS process exit codes mirror T4 verdicts 1:1.                            // | || [C.1] DOC_MAIN  ||
//   Parameters: reads os.Args[1:] and writes to os.Stdout.                                                          // | || [C.1] DOC_MN2   ||
//   Returns: terminates process cleanly via os.Exit(0|1|2).                                                         // | || [C.1] DOC_MN3   ||
//   Invariants: Single-line OS wrapper; all logic lives in testable ExecuteCmd.                                     // | || [C.1] DOC_MN4   ||
//   DAR: Exit 1 -> [E-LANG-0302 | Rollback]; Exit 2 -> [E-LANG-0304 | Halt].                                        // | || [C.1] DOC_MN5   ||
func main() {                                                                                                        // | || [C.1] FN_MAIN   ||
    os.Exit(ExecuteCmd(os.Args[1:], os.Stdout))                                                                    // ==| || [C.1] MAIN_EXIT ||
}                                                                                                                    // | || [C.1] FN_MAINE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects Block 4 CLI proof onto 4 safe-stop POSIX exit codes and Macro/Micro diagnostics.           | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Operators and Make targets rely on deterministic `0`/`1`/`2` exit codes with zero panics.           | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Non-`+1:PROCEED` exits reverse-walk `Closing <-- Audit <-- Body` to isolate the exact fault.        | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Double-Rail Walk ([MIN/REQ]) ]---------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits & Reverse-Walk Rails ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Exit 0: valid flags, PreflightCmd green & RunCmdProtocol completed cleanly )        | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Exit 0: `-dry-run` / `-status` probe held calmly at rest with zero disk writes )    | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Exit 1: unknown flag, out-of-corridor timeout, or pipeline failure caught )         | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Exit 2: broken static caliper or failed PreflightCmd locks binary fail-closed )     | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
// ProjectCmdRailLabel projects a CmdFlightCard onto its Double-Rail posture label string.                           // | || [C.2] DOC_PRL   ||
//   Parameters: card - value copy of CmdFlightCard from BuildCmdFlightCard.                                         // | || [C.2] DOC_PRL2  ||
//   Returns: "CLEAR:PROCEED", "CLEAR:AWAIT", "THROW:ROLLBACK", or "TRIP:HALT".                                      // | || [C.2] DOC_PRL3  ||
//   Invariants: Pure total function over (MacroCPI, MicroSI); never panics.                                         // | || [C.2] DOC_PRL4  ||
//   DAR: Maps [E-LANG-0304 | Halt] -> "TRIP:HALT", [E-LANG-0302 | Rollback] -> "THROW:ROLLBACK".                    // | || [C.2] DOC_PRL5  ||
func ProjectCmdRailLabel(card CmdFlightCard) string {                                                                // | || [C.2] FN_PRL    ||
    if card.MacroCPI <= 0 || card.MicroSI <= int8(CmdHalt) {                                                         // | || [C.2] PRL_H     ||
        return "TRIP:HALT"                                                                                           // | || [C.2] PRL_HR    ||
    }                                                                                                                // | || [C.2] PRL_HE    ||
    if card.MicroSI == int8(CmdRollback) {                                                                           // | || [C.2] PRL_R     ||
        return "THROW:ROLLBACK"                                                                                      // | || [C.2] PRL_RR    ||
    }                                                                                                                // | || [C.2] PRL_RE    ||
    if card.MicroSI == int8(CmdAwait) {                                                                              // | || [C.2] PRL_A     ||
        return "CLEAR:AWAIT"                                                                                         // | || [C.2] PRL_AR    ||
    }                                                                                                                // | || [C.2] PRL_AE    ||
    return "CLEAR:PROCEED"                                                                                         // ==| || [C.2] PRL_PR    ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
// ProjectCmdTryte5 projects a CmdFlightCard onto its Track 0 Tryte5 sentinel octet (243..249).                      // | || [C.2] DOC_PT5   ||
//   Parameters: card - value copy of CmdFlightCard to project onto Tryte5.                                          // | || [C.2] DOC_PT52  ||
//   Returns: 246 (PROCEED), 245 (AWAIT), 249 (ROLLBACK), or 243 (HALT).                                             // | || [C.2] DOC_PT53  ||
//   Invariants: Pure total mapping aligned to Track 0 Tryte5 sentinel table.                                        // | || [C.2] DOC_PT54  ||
//   DAR: Maps [E-LANG-0304] -> 243, [E-LANG-0302] -> 249, [W-LANG-0303] -> 245.                                     // | || [C.2] DOC_PT55  ||
func ProjectCmdTryte5(card CmdFlightCard) uint8 {                                                                    // | || [C.2] FN_PT5    ||
    if card.MacroCPI <= 0 || card.MicroSI <= int8(CmdHalt) {                                                         // | || [C.2] PT5_H     ||
        return 243                                                                                                   // | || [C.2] PT5_HR    ||
    }                                                                                                                // | || [C.2] PT5_HE    ||
    if card.MicroSI == int8(CmdRollback) {                                                                           // | || [C.2] PT5_R     ||
        return 249                                                                                                   // | || [C.2] PT5_RR    ||
    }                                                                                                                // | || [C.2] PT5_RE    ||
    if card.MicroSI == int8(CmdAwait) {                                                                              // | || [C.2] PT5_A     ||
        return 245                                                                                                   // | || [C.2] PT5_AR    ||
    }                                                                                                                // | || [C.2] PT5_AE    ||
    return 246                                                                                                     // ==| || [C.2] PT5_PR    ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Conductor Seal & Proof Card Reference | Z=0 RECORD ]--------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `CmdModuleID` matching Block 1 `@id` and `CmdSealed` earned joint baton constant.         | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Identifies every Track 7 Go CLI binary cleanly in logs, telemetry & `omnicheck` audits.             | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of commit lock.            | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Conductor Identity Constant & Earned Baton ([MIN/REQ]) ]------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Conductor ID & Baton ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
// CmdModuleID publishes the dot-separated CLI conductor identity matching Block 1 @id.                              // | || [C.3] DOC_ID    ||
const CmdModuleID string = "omnicode.track7.publishing.pdf_pipeline.cli"                                             // | || [C.3] SEAL_ID   ||
// CmdSealed is the earned compile-time joint baton certifying Block 1..5 closure (1).                               // | || [C.3] DOC_SLD   ||
const CmdSealed uint32 = 1                                                                                         // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic CLI Commit Gate & @closing_contract | Z=0 COMMIT ]-------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law via `CanCommitCmd` / `CommitCmdExit` and declares `@closing_contract`.          | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Ensures CLI actions commit ONLY on verified `+1:PROCEED` or `0:AWAIT` with clean POSIX exit code.   | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `CanCommitCmd` checks sealed baton & rail invariants; `CommitCmdExit` returns `(int, error)`.       | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic POSIX Exit Emitter ([STD]) ]----------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On / Rest Predicate & Atomic CLI Commit Gate ] - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
// CanCommitCmd returns true strictly when card satisfies CLI Commit Law invariants cleanly.                         // | || [C.4] DOC_CAN   ||
//   Parameters: card - value copy of CmdFlightCard seeking CLI commit clearance.                                    // | || [C.4] DOC_CAN2  ||
//   Returns: true iff CmdSealed==1, CmdModuleID!="", MacroCPI>0, MicroSI>=0 & ExitCode==0.                          // | || [C.4] DOC_CAN3  ||
//   Invariants: Pure O(1) Commit Law predicate; never mutates state.                                                // | || [C.4] DOC_CAN4  ||
//   DAR: Refusal triggers [E-LANG-0302 | Rollback] or [E-LANG-0304 | Halt] in CommitCmdExit.                        // | || [C.4] DOC_CAN5  ||
func CanCommitCmd(card CmdFlightCard) bool {                                                                         // | || [C.4] FN_CAN    ||
    return CmdSealed == 1 && CmdModuleID != "" &&                                                                    // | || [C.4] CAN_SLD   ||
        card.MacroCPI > 0 && card.MicroSI >= int8(CmdAwait) && card.ExitCode == CmdExitProceed                     // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
// CommitCmdExit verifies CanCommitCmd before returning the deterministic POSIX exit code.                           // | || [C.4] DOC_CMT   ||
//   Parameters: card - value copy of CmdFlightCard from BuildCmdFlightCard.                                         // | || [C.4] DOC_CMT2  ||
//   Returns: (card.ExitCode, nil) on pass_on/rest, or (card.ExitCode, ErrCmdFault) on refusal.                      // | || [C.4] DOC_CMT3  ||
//   Invariants: Atomic CLI Commit Law gate blocking unverified exit promotion.                                      // | || [C.4] DOC_CMT4  ||
//   DAR: [E-LANG-0302 | Rollback] / [E-LANG-0304 | Halt] on Commit Law refusal.                                     // | || [C.4] DOC_CMT5  ||
func CommitCmdExit(card CmdFlightCard) (int, error) {                                                                // | || [C.4] FN_CMT    ||
    if !CanCommitCmd(card) {                                                                                         // | || [C.4] CMT_CHK   ||
        return card.ExitCode, ErrCmdFault                                                                            // | || [C.4] CMT_ERR   ||
    }                                                                                                                // | || [C.4] CMT_END   ||
    return card.ExitCode, nil                                                                                      // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to Block 1 ruler.      | || [C.4] CMT_LAW   ||
// || | @closing_contract class=go_closing.cmd | archetype=go_cli_entry | role=cli_entrypoint                           | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=cmd_main | flight_card=true | readiness_probe=true | module_id=true                | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ zero_deps=true | cgo=false | no_leak=true | audience=tri | schema_tier=standard              | || [C.4] CONTR_5   ||
// || | @closing_contract+ subsections=4 | groups=4                                                                     | || [C.4] CONTR_6   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Runs self-checks first, executes the PDF manual build cleanly, and returns clear codes.: || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Keeps `func main()` as a one-line `ExecuteCmd` delegate so flag parsing,         : || [C.5] INTERMED  ||
// ||   :   dry-runs, Flight Cards, and exit codes stay 100% testable under `go test -race`.                            : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-external-dep Go 1.26 `cmd_main` closing port publishing            : || [C.5] ENGINE    ||
// ||   :   `CmdModuleID`, `CmdSealed`, `CmdFlightCard`, POSIX exit map & derived ALGO-02 V2 3rd key cleanly.           : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Exit 0; calipers, preflight & triad clear and pipeline finishes clean.     : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Exit 0; --status / --dry-run preview holds calmly at rest.                 : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Exit 1; bad flag, unknown filter, or runtime error returns safely.         : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Exit 2; failed PreflightCmd locks binary fail-closed for inspection.       : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Deuteronomy 17:17 (open:WEB) [C22.36[-00--]]                                             : || [C.5] 3RD_KEY   ||
// ||   :   "Neither shall he multiply wives to himself, that his heart not turn away..."                               : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
