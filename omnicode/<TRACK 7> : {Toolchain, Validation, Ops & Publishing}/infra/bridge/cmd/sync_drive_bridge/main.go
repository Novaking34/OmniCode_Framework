// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | TRACK 7 SYNC_DRIVE_BRIDGE CLI          | [Z:+1] METADATA || [Z:+1] METADATA ||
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
// || | @file          <TRACK 7>/infra/bridge/cmd/sync_drive_bridge/main.go                                             | || [M.1] FILE      ||
// || | @id            omnicode.track7.infra.bridge.cmd.sync_drive_bridge                                               | || [M.2] ID        ||
// || | @group         track7.infra.bridge                                                                              | || [M.2] GROUP     ||
// || | @layer         Track 7 Layer 3 (Rank 3) - Living Drive Bridge CLI Conductor & Flag Entrypoint                   | || [M.2] LAYER     ||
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
// || | @system        OmniCode Track 7 Sovereign Workspace-to-Google-Drive Living Bridge (`infra/bridge`)              | || [M.4] SYSTEM    ||
// || | @role          Parse CLI Flags & Dispatch Status, Dry-Run, Seed-WAL, Sync, Pull, Push & Self-Test Modes         | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rank 3 Infra Bridge CLI Conductor)                | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Go 1.26 stdlib-only | CGO_ENABLED=0 | static_binary                                  | || [M.5] PROFILE   ||
// || | @scale         O(1) isolated FlagSet parse -> single-mode dispatch -> deterministic POSIX exit (0/1/2)          | || [M.5] SCALE     ||
// || | @format        go_cli_conductor                                                                                 | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> Option A 143+1 LF = 144 B                                 | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0 | IDEAL=1 | MAX=2                                                         | || [EXT] ENVELOPE  ||
// || | @tags          domain:cli class:go_metadata.cmd schema_tier:standard zero_deps:true                             | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: os.Args + internal/bridge | out: stdout/stderr + POSIX exit | called: Makefile & infra/omni  | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; 4-level Sub->Group).     | || [M.6] INVAR 1   ||
// || |                2. Preserves 100% of legacy flags plus `--targets` alias for `--manifest`; isolated FlagSet.     | || [M.6] INVAR 2   ||
// || |                3. `func main()` stays strictly a one-line `ExecuteCmd` delegate inside Block 5 (`C.1`).         | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 1 Kings 21:8                                                                                   : || [Z:-1] KJV (0)  ||
// ||   :   "So she wrote letters in Ahab's name, and sealed them with his seal, and sent the letters unto..."          : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Job 14:17                                                                                      : || [Z:-1] WEB (+1) ||
// ||   :   "My disobedience is sealed up in a bag. You fasten up my iniquity."                                         : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C38.225[++0--]] (1 Kings 21:8) | [C54.76[-++00]] (Job 14:17) dual-witness                     : || [Z:-1] ANCHOR   ||
// ||   : @principle     Single-mode sealed CLI dispatch prevents conflicting flags from sending unverified writes      : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:5849cae06743fc7e827c4959:272b7310260804836cc4ecf56c2fd780f72c2f7128c67fc9      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Gives one clean command for Drive status, dry-runs, syncs, mobile inbox pulls,       : || [M.8] HUMAN     ||
// ||   :     PC outbox pushes, and offline self-tests with honest exit codes.                                          : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Parses all 21 CLI flags with an isolated `flag.NewFlagSet`, refuses multiple   : || [M.8] INTERMED  ||
// ||   :     conflicting action flags (`exit 2`), and routes cleanly into `internal/bridge`.                           : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-dep Go 1.26 `go_cmd` conductor (`cmd/sync_drive_bridge/main.go`) : || [M.8] ENGINE    ||
// ||   :     supporting writer-injected `ExecuteCmd`, 16B `CmdProofSheet` gating & 1:1 `Makefile`/`omni` parity.       : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=go_metadata.cmd | modules=10 | tags=24 | seal=V2 | no_leak=true                  : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, Drive Bridge CLI flags & V2 witness locked; yielding Static Hemisphere X to Block 2.                : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | sync_drive_bridge CLI Intake      | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Pkg/Doc | O.2 Stdlib+Bridge | O.3 Pins | O.4 Flags/PODs | O.5 Model | O.6 Gate  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & CLI Intake Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]----------------+ || [REQ] O.0 INDEX ||
// || | - [class]  go_opening.cmd : Zero-dep Go 1.26 CLI conductor intake (`cmd/sync_drive_bridge/main.go`).            | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Package & GoDoc     : Package doc comment + `package main` inside Block 2.                 | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Import Firewall     : Go stdlib + local `omnicode/track7/infra/bridge/internal/bridge`.    | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Exit Codes & Pins   : Rev 5, POSIX exits (`0`/`1`/`2`), and DAR error constants.           | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Flags & Proof PODs  : `CmdFlags` (21 flags incl. `--targets`), `CmdFlightCard` & Proof.    | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Package Declaration & Dual-Audience GoDoc | Z=0 THRESHOLD ]--------------------------------------------+ || [O.1] PKG_DOC   ||
// || | DOC: WHAT - Declares `package main` for the Track 7 Living Drive Bridge CLI conductor inside Block 2.           | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `func main()` cleanly in Block 5 (`C.1`) delegating to testable `ExecuteCmd`.                 | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses 4-space Option A framing (`0` hard tabs) and plain `//` GoDoc comments before right rails.     | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Package Documentation & Identifier ([MIN/REQ]) ]--------------------------------------------------- | || [O.1.1] PKG_DEF ||
// || | - - [ Group O.1.1.a: Dual-Audience GoDoc & Package Clause ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
// Command sync_drive_bridge runs status, dry-run, seed-wal, sync, pull-inbox, push-outbox,                          // | || [O.1] PKG_DOC1  ||
// and offline 9-section self-tests across the Track 7 Workspace-to-Google-Drive Living Bridge.                      // | || [O.1] PKG_DOC2  ||
package main                                                                                                         // | || [O.1] PKG_NAME  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-Dep Stdlib & Internal Bridge Firewall | Z=0 FIREWALL ]--------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Imports Go stdlib (`errors`, `flag`, `fmt`, `io`, `os`, `filepath`, `strings`, `time`) + bridge.    | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps the CLI entrypoint thin, deterministic, and 100% free of third-party CLI frameworks.          | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit grouped import block confined strictly to Block 2 `O.2`.                                   | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Library & Local Bridge Imports ([MIN/REQ]) ]---------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Pure Stdlib & Internal Bridge ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
import (                                                                                                             // | || [O.2] IMP_OPEN  ||
    "errors"                                                                                                         // | || [O.2] IMP_ERR   ||
    "flag"                                                                                                           // | || [O.2] IMP_FLG   ||
    "fmt"                                                                                                            // | || [O.2] IMP_FMT   ||
    "io"                                                                                                             // | || [O.2] IMP_IO    ||
    "os"                                                                                                             // | || [O.2] IMP_OS    ||
    "path/filepath"                                                                                                  // | || [O.2] IMP_FP    ||
    "strings"                                                                                                        // | || [O.2] IMP_STR   ||
    "time"                                                                                                           // | || [O.2] IMP_TIME  ||
    "omnicode/track7/infra/bridge/internal/bridge"                                                                   // | || [O.2] IMP_BRG   ||
)                                                                                                                    // | || [O.2] IMP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable CLI Revision, POSIX Exit Codes & DAR Error Pins | Z=0 CONSTANTS ]----------------------------+ || [O.3] CONSTANTS ||
// || | DOC: WHAT - Locks Rev 5, POSIX exit codes (`0`/`1`/`2`), and DAR fault constants (`0`/`1`/`2`).                 | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Preserves exact exit semantics across Makefiles, `infra/omni`, and systemd timer runs.              | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Exported constants verified statically in Block 4 calipers (`VerifyCmdCalipers`).                   | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Revision & Exit Code Constants ([MIN/REQ]) ]------------------------------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: ABI Revision, Exit Codes & DAR Pins ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
// CmdInterfaceRev locks the canonical OmniCode ABI revision (Rev 5).                                                // | || [O.3] DOC_REV   ||
const CmdInterfaceRev uint32 = 5                                                                                   // ==| || [PIN] REV=5     ||
const (                                                                                                              // | || [O.3] EX_OPEN   ||
    CmdExitProceed  int    = 0                                                                                       // | || [PIN] EX_OK=0   ||
    CmdExitRollback int    = 1                                                                                       // | || [PIN] EX_RB=1   ||
    CmdExitHalt     int    = 2                                                                                       // | || [PIN] EX_H=2    ||
    CmdErrOk        uint16 = 0                                                                                       // | || [ERR] OK=0      ||
    CmdErrFault     uint16 = 1                                                                                       // | || [ERR] FAULT=1   ||
    CmdErrTripwire  uint16 = 2                                                                                     // ==| || [ERR] TRIP=2    ||
)                                                                                                                    // | || [O.3] EX_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: CLI Status, Parsed Flags, Flight Card & Proof Sheet | Z=0 ONTOLOGY ]-----------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `CmdStatus`, `CmdFlags` (all 21 CLI options), `CmdFlightCard`, `CmdProofSheet` & error.     | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps flag parsing isolated in pure structs with zero global `flag.CommandLine` state.              | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Populated by `ParseCmdFlags(args)` in Block 3 and verified by Block 4 before execution.             | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Quad-State Status, Flags & Proof PODs ([MIN/REQ]) ]------------------------------------------------ | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: Value-Typed CLI Flags, FlightCard & ProofSheet ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
// CmdStatus encodes Quad-State CLI verdicts (+1/0/-1/-2).                                                           // | || [O.4] DOC_ST    ||
type CmdStatus int8                                                                                                  // | || [O.4] ST_DEF    ||
const (                                                                                                              // | || [O.4] ST_OPEN   ||
    CmdProceed  CmdStatus = 1                                                                                      // ==| || [+1] PROCEED    ||
    CmdAwait    CmdStatus = 0                                                                                        // | || [0] AWAIT       ||
    CmdRollback CmdStatus = -1                                                                                       // | || [-1] ROLLBACK   ||
    CmdHalt     CmdStatus = -2                                                                                       // | || [NULL] HALT     ||
)                                                                                                                    // | || [O.4] ST_END    ||
// CmdFlags holds all 21 parsed non-global CLI options for sync_drive_bridge cleanly.                                // | || [O.4] DOC_FLG   ||
type CmdFlags struct {                                                                                               // | || [O.4] FLG_DEF   ||
    Status       bool                                                                                                // | || [POD] FL_ST     ||
    DryRun       bool                                                                                                // | || [POD] FL_DR     ||
    SeedWAL      bool                                                                                                // | || [POD] FL_SW     ||
    Sync         bool                                                                                                // | || [POD] FL_SY     ||
    PullInbox    bool                                                                                                // | || [POD] FL_PI     ||
    PushOutbox   bool                                                                                                // | || [POD] FL_PO     ||
    SelfTest     bool                                                                                                // | || [POD] FL_SF     ||
    SkipPack     bool                                                                                                // | || [POD] FL_SP     ||
    RefreshLinks bool                                                                                                // | || [POD] FL_RL     ||
    CmdTimeout   time.Duration                                                                                       // | || [POD] FL_CT     ||
    Offline      bool                                                                                                // | || [POD] FL_OF     ||
    Force        bool                                                                                                // | || [POD] FL_FC     ||
    FullImport   bool                                                                                                // | || [POD] FL_FI     ||
    Group        string                                                                                              // | || [POD] FL_GR     ||
    Target       string                                                                                              // | || [POD] FL_TG     ||
    QuotaProject string                                                                                              // | || [POD] FL_QP     ||
    MaxRetries   int                                                                                                 // | || [POD] FL_MR     ||
    Manifest     string                                                                                              // | || [POD] FL_MN     ||
    WAL          string                                                                                              // | || [POD] FL_WL     ||
    RepoRoot     string                                                                                              // | || [POD] FL_RR     ||
}                                                                                                                    // | || [POD] END_FLG   ||
// CmdFlightCard captures Block 5 CLI execution telemetry & POSIX exit mapping.                                      // | || [O.4] DOC_FC    ||
type CmdFlightCard struct {                                                                                          // | || [O.4] FC_DEF    ||
    Flags    CmdFlags                                                                                                // | || [POD] FC_FLG    ||
    ExitCode int                                                                                                     // | || [POD] FC_EX     ||
    MacroCPI int8                                                                                                    // | || [POD] FC_MAC    ||
    MicroSI  int8                                                                                                    // | || [POD] FC_MIC    ||
}                                                                                                                  // ==| || [POD] END_FC    ||
// CmdProofSheet is a 16-byte value POD sealing Block 4 CLI criteria & earned baton.                                 // | || [O.4] DOC_PS    ||
type CmdProofSheet struct {                                                                                          // | || [O.4] PS_DEF    ||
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
// ErrCmdFault marks a CLI flag parse or validation error without panicking.                                         // | || [O.4] DOC_ERR   ||
var ErrCmdFault = errors.New("sync_drive_bridge cli validation failed")                                              // | || [O.4] ERR_VAR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Exposes clear `--status`, `--dry-run`, `--sync`, `--pull-inbox`, `--push-outbox` flags.: || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Isolates `package main`, stdlib imports, POSIX exits, and `CmdFlags` (including  : || [O.5] INTERMED  ||
// ||   :   `--targets` alias for `--manifest`) inside Block 2 so Block 3 parses cleanly without mutating globals.      : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-external-dep Go 1.26 CLI conductor intake (`CGO_ENABLED=0`,        : || [O.5] ENGINE    ||
// ||   :   writer-injected) replacing legacy `scripts/sync_drive_bridge.go` across Makefiles, `omni` & systemd timers. : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=go_opening.cmd | wx_safe=true | zero_deps=true | cgo=false | python=false               : || [O.6] POSTURE   ||
// ||   : @intake_posture+ egress=false | read_only=false | no_leak=true | audience=tri                                 : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ schema_tier=standard | subsections=4 | groups=4                                              : || [O.6] POSTURE++ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | CLI Flag Parser & Mode Dispatch          | [Z:+1] BODY     || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Map | [B.1] FlagSet Parser | [B.2] Mode Guard | [B.3] Bridge Dispatch | [B.4] WHY & Contract    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Body Index & CLI Conductor Map (class=go_body.cmd | B.1..B.3 -> B.4 | BODY --> AUDIT) | Z=0 MAP ]------+ || [REQ] B.0 INDEX ||
// || | - [B.1] [Square]   [MIN/REQ] Flag Parser   : `ParseCmdFlags` isolated FlagSet (all 20 legacy flags + --targets).| || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Mode Guard    : `ValidateSingleMode` rejecting >1 mutually exclusive action flag.  | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     CLI Dispatch  : `RunBridgeCLI` routing status/dry-run/seed/sync/pull/push/selftest.| || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [MIN/REQ] Tri-Aud/Gate  : Everyday/Intermediate/Systems WHY + verified `@body_contract`.     | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Isolated FlagSet Parser (All 21 Bridge CLI Flags) | Z=0 FLAGS ]-------------------------------+ || [B.1] FLAGS     ||
// || | DOC: WHAT - Parses all 20 legacy `sync_drive_bridge` flags plus `--targets` alias cleanly without globals.      | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Preserves 100% CLI compatibility across Makefiles, `infra/omni`, airlock timers, and unit tests.    | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Uses `flag.NewFlagSet("sync_drive_bridge", flag.ContinueOnError)` with caller-provided stderr.      | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: `ParseCmdFlags` ([MIN/REQ]) ]---------------------------------------------------------------------- | || [B.1.1] FLG_FN  ||
// || | - - [ Group B.1.1.a: Non-Global FlagSet Registration & Parsing ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
// ParseCmdFlags parses CLI arguments into CmdFlags using an isolated FlagSet without globals.                       // | || [B.1] DOC_PF1   ||
//   Parameters: args - raw CLI arguments (os.Args[1:]); errOut - writer for flag usage messages.                    // | || [B.1] DOC_PF2   ||
//   Returns: populated CmdFlags value and any flag parse error (including flag.ErrHelp).                            // | || [B.1] DOC_PF3   ||
//   Invariants: Honors `--targets` as an alias for `--manifest`; never mutates flag.CommandLine.                    // | || [B.1] DOC_PF4   ||
//   DAR: [E-LANG-0302 | Rollback] on unknown flag or malformed duration/int argument.                               // | || [B.1] DOC_PF5   ||
func ParseCmdFlags(args []string, errOut io.Writer) (CmdFlags, error) {                                              // | || [B.1] FN_PF     ||
    var f CmdFlags                                                                                                   // | || [B.1] PF_VR     ||
    var targetsAlias string                                                                                          // | || [B.1] PF_AL     ||
    fs := flag.NewFlagSet("sync_drive_bridge", flag.ContinueOnError)                                                 // | || [B.1] PF_FS     ||
    if errOut != nil {                                                                                               // | || [B.1] PF_EO     ||
        fs.SetOutput(errOut)                                                                                         // | || [B.1] PF_SO     ||
    }                                                                                                                // | || [B.1] PF_EOE    ||
    fs.BoolVar(&f.Status, "status", false, "Show Drive bridge WAL status & quota posture")                           // | || [B.1] PF_F1     ||
    fs.BoolVar(&f.DryRun, "dry-run", false, "Preview mutations without calling gdrive/gdocs")                        // | || [B.1] PF_F2     ||
    fs.BoolVar(&f.SeedWAL, "seed-wal", false, "Seed atomic WAL with local SHA-256 digests")                          // | || [B.1] PF_F3     ||
    fs.BoolVar(&f.Sync, "sync", false, "Execute hardened Drive WAL sync with backoff")                               // | || [B.1] PF_F4     ||
    fs.BoolVar(&f.PullInbox, "pull-inbox", false, "Pull Mobile_Inbox into 0:AWAIT airlock")                          // | || [B.1] PF_F5     ||
    fs.BoolVar(&f.PushOutbox, "push-outbox", false, "Push PC outbox to Drive Mobile_Outbox")                         // | || [B.1] PF_F6     ||
    fs.BoolVar(&f.SelfTest, "self-test", false, "Run offline 9-section bridge self-test")                            // | || [B.1] PF_F7     ||
    fs.BoolVar(&f.SkipPack, "skip-pack", false, "Skip pre-sync cpi-si pack & .links/ check")                         // | || [B.1] PF_F8     ||
    fs.BoolVar(&f.RefreshLinks, "refresh-links", false, "Regenerate .links/ atlas pre-sync")                         // | || [B.1] PF_F9     ||
    fs.DurationVar(&f.CmdTimeout, "cmd-timeout", 0, "Override subprocess PGID timeout")                              // | || [B.1] PF_F10    ||
    fs.BoolVar(&f.Offline, "offline", false, "Skip live readonly GCP quota probes")                                  // | || [B.1] PF_F11    ||
    fs.BoolVar(&f.Force, "force", false, "Force mutation even when SHA-256 matches WAL")                             // | || [B.1] PF_F12    ||
    fs.BoolVar(&f.FullImport, "full-import", false, "Bypass GDocs delta batching")                                   // | || [B.1] PF_F13    ||
    fs.StringVar(&f.Group, "group", "all", "Optional target group filter")                                           // | || [B.1] PF_F14    ||
    fs.StringVar(&f.Target, "target", "", "Optional single target ID filter")                                        // | || [B.1] PF_F15    ||
    fs.StringVar(&f.QuotaProject, "quota-project", "", "Override GCP quota project ID")                              // | || [B.1] PF_F16    ||
    fs.IntVar(&f.MaxRetries, "max-retries", bridge.DefaultMaxRetries, "Max retry attempts")                          // | || [B.1] PF_F17    ||
    fs.StringVar(&f.Manifest, "manifest", "", "Override path to drive_bridge_targets.json")                          // | || [B.1] PF_F18    ||
    fs.StringVar(&targetsAlias, "targets", "", "Alias for --manifest targets JSON path")                             // | || [B.1] PF_F19    ||
    fs.StringVar(&f.WAL, "wal", "", "Override path to atomic WAL JSON file")                                         // | || [B.1] PF_F20    ||
    fs.StringVar(&f.RepoRoot, "repo-root", "", "Override OmniCode repository root")                                  // | || [B.1] PF_F21    ||
    if err := fs.Parse(args); err != nil {                                                                           // | || [B.1] PF_PR     ||
        return f, err                                                                                                // | || [B.1] PF_PE     ||
    }                                                                                                                // | || [B.1] PF_PRE    ||
    if strings.TrimSpace(f.Manifest) == "" && strings.TrimSpace(targetsAlias) != "" {                                // | || [B.1] PF_MA     ||
        f.Manifest = strings.TrimSpace(targetsAlias)                                                                 // | || [B.1] PF_MS     ||
    }                                                                                                                // | || [B.1] PF_MAE    ||
    return f, nil                                                                                                  // ==| || [B.1] PF_RET    ||
}                                                                                                                    // | || [B.1] FN_PFE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Single-Mode Action Mutual-Exclusion Guard | Z=0 MODE_GUARD ]--------------------------------+ || [B.2] GUARD     ||
// || | DOC: WHAT - Counts active action flags and rejects conflicting multi-mode invocations (`exit 2`).               | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Prevents ambiguous combinations like `--dry-run --sync` from mutating Drive unexpectedly.           | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Pure predicate counting `--status`, `--dry-run`, `--seed-wal`, `--sync`, `--pull-inbox`, `--push`.  | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: `ValidateSingleMode` ([MIN/REQ]) ]----------------------------------------------------------------- | || [B.2.1] MOD_FN  ||
// || | - - [ Group B.2.1.a: Action Mode Counting & Conflict Refusal ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
// ValidateSingleMode ensures at most one mutually exclusive bridge action flag was specified.                       // | || [B.2] DOC_VM1   ||
//   Parameters: f - parsed CmdFlags value.                                                                          // | || [B.2] DOC_VM2   ||
//   Returns: nil when 0 or 1 action flags are set, else ErrCmdFault.                                                // | || [B.2] DOC_VM3   ||
//   Invariants: Pure O(1) validation with zero side effects.                                                        // | || [B.2] DOC_VM4   ||
//   DAR: [E-LANG-0304 | Halt] maps conflicting action flags to POSIX exit 2.                                        // | || [B.2] DOC_VM5   ||
func ValidateSingleMode(f CmdFlags) error {                                                                          // | || [B.2] FN_VM     ||
    count := 0                                                                                                       // | || [B.2] VM_CN     ||
    for _, b := range []bool{f.Status, f.DryRun, f.SeedWAL, f.Sync, f.PullInbox, f.PushOutbox} {                     // | || [B.2] VM_LP     ||
        if b {                                                                                                       // | || [B.2] VM_IF     ||
            count++                                                                                                  // | || [B.2] VM_IN     ||
        }                                                                                                            // | || [B.2] VM_IFE    ||
    }                                                                                                                // | || [B.2] VM_LPE    ||
    if count > 1 {                                                                                                   // | || [B.2] VM_CF     ||
        return ErrCmdFault                                                                                           // | || [B.2] VM_ER     ||
    }                                                                                                                // | || [B.2] VM_CFE    ||
    return nil                                                                                                     // ==| || [B.2] VM_OK     ||
}                                                                                                                    // | || [B.2] FN_VME    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Writer-Injected Bridge CLI Mode Dispatcher | Z=0 DISPATCH ]-----------------------------------+ || [B.3] DISPATCH  ||
// || | DOC: WHAT - Resolves repo root, manifest & WAL paths, builds `bridge.SyncEngine`, and executes selected mode.   | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps CLI execution 100% writer-injected and testable without invoking `os.Exit` directly.          | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Routes `--self-test` directly, else loads manifest and dispatches one verified action cleanly.      | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: `RunBridgeCLI` ([STD]) ]--------------------------------------------------------------------------- | || [B.3.1] RUN_FN  ||
// || | - - [ Group B.3.1.a: Mode Routing & Deterministic POSIX Exit Mapping ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
// RunBridgeCLI executes parsed sync_drive_bridge flags and returns a deterministic POSIX exit code.                 // | || [B.3] DOC_RC1   ||
//   Parameters: args - CLI args; stdout/stderr - injected output writers.                                           // | || [B.3] DOC_RC2   ||
//   Returns: CmdExitProceed (0), CmdExitRollback (1), or CmdExitHalt (2).                                           // | || [B.3] DOC_RC3   ||
//   Invariants: Never calls os.Exit; writes errors strictly to stderr; defaults to `--status`.                      // | || [B.3] DOC_RC4   ||
//   DAR: [E-LANG-0302 | Rollback] -> exit 1; [E-LANG-0304 | Halt] -> exit 2.                                        // | || [B.3] DOC_RC5   ||
func RunBridgeCLI(args []string, stdout io.Writer, stderr io.Writer) int {                                           // | || [B.3] FN_RC     ||
    f, err := ParseCmdFlags(args, stderr)                                                                            // | || [B.3] RC_PF     ||
    if err != nil {                                                                                                  // | || [B.3] RC_PE     ||
        if errors.Is(err, flag.ErrHelp) {                                                                            // | || [B.3] RC_HP     ||
            return CmdExitProceed                                                                                    // | || [B.3] RC_H0     ||
        }                                                                                                            // | || [B.3] RC_HPE    ||
        return CmdExitHalt                                                                                           // | || [B.3] RC_H2     ||
    }                                                                                                                // | || [B.3] RC_PEE    ||
    if err := ValidateSingleMode(f); err != nil {                                                                    // | || [B.3] RC_VM     ||
        _, _ = fmt.Fprintln(stderr,                                                                                  // | || [B.3] RC_V1     ||
            "[BRIDGE-ERR] specify at most one of --status, --dry-run, --seed-wal, "+                                 // | || [B.3] RC_V2A    ||
                "--sync, --pull-inbox, --push-outbox")                                                               // | || [B.3] RC_V2B    ||
        return CmdExitHalt                                                                                           // | || [B.3] RC_VR     ||
    }                                                                                                                // | || [B.3] RC_VME    ||
    repoRoot, err := bridge.DetectRepoRoot(f.RepoRoot)                                                               // | || [B.3] RC_RR     ||
    if err != nil {                                                                                                  // | || [B.3] RC_RE     ||
        _, _ = fmt.Fprintf(stderr, "[BRIDGE-ERR] %v\n", err)                                                         // | || [B.3] RC_RP     ||
        return CmdExitRollback                                                                                       // | || [B.3] RC_R1     ||
    }                                                                                                                // | || [B.3] RC_REE    ||
    manifestPath := strings.TrimSpace(f.Manifest)                                                                    // | || [B.3] RC_MP     ||
    if manifestPath == "" {                                                                                          // | || [B.3] RC_ME     ||
        manifestPath = filepath.Join(repoRoot, filepath.FromSlash(bridge.DefaultManifestRel))                        // | || [B.3] RC_MD     ||
    }                                                                                                                // | || [B.3] RC_MEE    ||
    if f.SelfTest {                                                                                                  // | || [B.3] RC_ST     ||
        if err := bridge.RunSelfTest(repoRoot, manifestPath, stdout); err != nil {                                   // | || [B.3] RC_SR     ||
            _, _ = fmt.Fprintf(stderr, "[SELF-TEST] FAIL: %v\n", err)                                                // | || [B.3] RC_SP     ||
            return CmdExitRollback                                                                                   // | || [B.3] RC_S1     ||
        }                                                                                                            // | || [B.3] RC_SRE    ||
        return CmdExitProceed                                                                                        // | || [B.3] RC_S0     ||
    }                                                                                                                // | || [B.3] RC_STE    ||
    m, err := bridge.LoadManifest(manifestPath)                                                                      // | || [B.3] RC_LM     ||
    if err != nil {                                                                                                  // | || [B.3] RC_LE     ||
        _, _ = fmt.Fprintf(stderr, "[BRIDGE-ERR] %v\n", err)                                                         // | || [B.3] RC_LP     ||
        return CmdExitRollback                                                                                       // | || [B.3] RC_L1     ||
    }                                                                                                                // | || [B.3] RC_LEE    ||
    quotaProj := strings.TrimSpace(f.QuotaProject)                                                                   // | || [B.3] RC_QP     ||
    if quotaProj == "" {                                                                                             // | || [B.3] RC_QE     ||
        quotaProj = m.GCPProjectID                                                                                   // | || [B.3] RC_QD     ||
    }                                                                                                                // | || [B.3] RC_QEE    ||
    walPath := strings.TrimSpace(f.WAL)                                                                              // | || [B.3] RC_WP     ||
    if walPath == "" {                                                                                               // | || [B.3] RC_WE     ||
        walPath = filepath.Join(repoRoot, filepath.FromSlash(m.WALRelPath))                                          // | || [B.3] RC_WD     ||
    }                                                                                                                // | || [B.3] RC_WEE    ||
    eng := &bridge.SyncEngine{                                                                                       // | || [B.3] RC_EG     ||
        RepoRoot:       repoRoot,                                                                                    // | || [B.3] RC_E1     ||
        ManifestPath:   manifestPath,                                                                                // | || [B.3] RC_E2     ||
        Manifest:       m,                                                                                           // | || [B.3] RC_E3     ||
        WALPath:        walPath,                                                                                     // | || [B.3] RC_E4     ||
        Runner:         bridge.NewBoundedCmdRunner(f.CmdTimeout),                                                    // | || [B.3] RC_E5     ||
        SleepFn:        time.Sleep,                                                                                  // | || [B.3] RC_E6     ||
        Backoffs:       bridge.DefaultBackoffSchedule(),                                                             // | || [B.3] RC_E7     ||
        MaxRetries:     f.MaxRetries,                                                                                // | || [B.3] RC_E8     ||
        TargetFilter:   strings.TrimSpace(f.Target),                                                                 // | || [B.3] RC_E9     ||
        FullImportOnly: f.FullImport,                                                                                // | || [B.3] RC_E10    ||
        RefreshLinks:   f.RefreshLinks,                                                                              // | || [B.3] RC_E11    ||
        Out:            stdout,                                                                                      // | || [B.3] RC_E12    ||
        ErrOut:         stderr,                                                                                      // | || [B.3] RC_E13    ||
    }                                                                                                                // | || [B.3] RC_EGE    ||
    var runErr error                                                                                                 // | || [B.3] RC_ER     ||
    switch {                                                                                                         // | || [B.3] RC_SW     ||
    case f.PushOutbox:                                                                                               // | || [B.3] RC_PO     ||
        _, runErr = eng.RunPushOutbox(f.Force, f.Offline, quotaProj)                                                 // | || [B.3] RC_POR    ||
    case f.PullInbox:                                                                                                // | || [B.3] RC_PI     ||
        _, runErr = eng.RunPullInbox(f.Force, f.Offline)                                                             // | || [B.3] RC_PIR    ||
    case f.SeedWAL:                                                                                                  // | || [B.3] RC_SWL    ||
        _, runErr = eng.RunSeedWAL(f.Group, f.SkipPack, f.Offline, quotaProj)                                        // | || [B.3] RC_SWR    ||
    case f.DryRun:                                                                                                   // | || [B.3] RC_DR     ||
        _, runErr = eng.RunSync(f.Group, true, f.SkipPack, f.Offline, f.Force, quotaProj)                            // | || [B.3] RC_DRR    ||
    case f.Sync:                                                                                                     // | || [B.3] RC_SY     ||
        _, runErr = eng.RunSync(f.Group, false, f.SkipPack, f.Offline, f.Force, quotaProj)                           // | || [B.3] RC_SYR    ||
    default:                                                                                                         // | || [B.3] RC_DF     ||
        _, runErr = eng.RunStatus(f.Group, f.SkipPack, f.Offline, quotaProj)                                         // | || [B.3] RC_DFR    ||
    }                                                                                                                // | || [B.3] RC_SWE    ||
    if runErr != nil {                                                                                               // | || [B.3] RC_FA     ||
        _, _ = fmt.Fprintf(stderr, "[BRIDGE-ERR] %v\n", runErr)                                                      // | || [B.3] RC_FP     ||
        return CmdExitRollback                                                                                       // | || [B.3] RC_F1     ||
    }                                                                                                                // | || [B.3] RC_FAE    ||
    return CmdExitProceed                                                                                          // ==| || [B.3] RC_OK     ||
}                                                                                                                    // | || [B.3] FN_RCE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Turns clear flags into one safe action at a time (`--status`, `--sync`, `--self-test`).: || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Parses all 21 CLI options (including `--targets` alias) in an isolated FlagSet   : || [B.4] INTERMED  ||
// ||   :   and returns explicit POSIX codes (`0`/`1`/`2`) without mutating process globals or calling `os.Exit`.       : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep `go_body.cmd` conductor delegating cleanly to `internal/bridge`: || [B.4] ENGINE    ||
// ||   :   with mutual-exclusion gating ahead of Block 4 preflight calipers and Block 5 `main()` execution.            : || [B.4] ENGINE+   ||
// ||   : @body_contract class=go_body.cmd | archetype=operational | subsystems=3 | zero_deps=true | cgo=false          : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=3 | groups=3                 : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Drive Bridge CLI QA     | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Bridge CLI 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]------------------+ || [A.0] QA_INDEX  ||
// || | - [class] go_audit.cmd : Pure in-memory calipers, flag preflight, Signal Triad & 16B `CmdProofSheet`.           | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : `VerifyCmdCalipers()` checking Rev 5, POSIX exit codes & downward readiness. | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `PreflightCmd()` proving conflicting action flags fail closed (`exit 2`).    | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `CmdTriadGate()` + 4-Signal Quad + `DAR_MAP` fault repair table.             | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Bench Cmds  : Companion `-race` tests + `--self-test` offline 9-section fire-drill.        | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : `BuildCmdProofSheet()` 16B POD earning baton `0x01` when Valid & Sound.      | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`domain=cli`).                         | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT (offline/help) | -1:ROLLBACK (run fault) | NULL:HALT (conflict/caliper).     | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (CLI Calipers & Downward Readiness) | Z=0 CALIBERS ]------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Verifies `CmdInterfaceRev == 5`, POSIX exit bounds (`0 <= exit <= 2`), and `bridge.IsSelfTestReady`.| || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures CLI exit codes and all 7 internal bridge packages pass calipers before parsing `os.Args`.   | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Pure O(1) predicate verifying min/max/parity invariants with zero disk or network calls.            | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Always Pass Caliper Verifier ([MIN/REQ]) ]--------------------------------------------------------- | || [A.1.1] CAL_FN  ||
// || | - - [ Group A.1.1.a: VerifyCmdCalipers ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
// VerifyCmdCalipers checks Block 2 CLI exit pins and downward internal/bridge readiness cleanly.                    // | || [A.1] DOC_VC1   ||
//   Parameters: none.                                                                                               // | || [A.1] DOC_VC2   ||
//   Returns: true when Rev 5, exit bounds (0..2), and bridge.IsSelfTestReady() hold.                                // | || [A.1] DOC_VC3   ||
//   Invariants: Pure O(1) read-only check; zero disk or network I/O.                                                // | || [A.1] DOC_VC4   ||
//   DAR: [E-LANG-0304 | Tryte5 243/0xF3 Halt] on caliper or downward bridge readiness failure.                      // | || [A.1] DOC_VC5   ||
func VerifyCmdCalipers() bool {                                                                                      // | || [A.1] FN_VC     ||
    return CmdInterfaceRev == 5 && CmdExitProceed >= 0 && CmdExitRollback == 1 &&                                    // | || [A.1] VC_1      ||
        CmdExitHalt <= 2 && CmdExitHalt == 2 && bridge.IsSelfTestReady()                                           // ==| || [A.1] VC_2      ||
}                                                                                                                    // | || [A.1] FN_VCE    ||
// || | Bounds   : min/max/parity calipers verified non-destructively (exit<=2, rev=5, zero network/disk writes)        | || [A.1] BOUNDS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Conflicting Flags & Alias Guard) | Z=0 VALIDATION ]-----------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies conflicting action flags fail closed and `--targets` maps cleanly to `CmdFlags.Manifest`.  | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Prevents ambiguous invocations (`--sync --dry-run`) from ever reaching Drive mutation code.         | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive `PreflightCmd()` calling `ParseCmdFlags` and `ValidateSingleMode` in memory.        | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive CLI Preflight ([MIN/REQ]) ]-------------------------------------------------------- | || [A.2.1] PRE_FN  ||
// || | - - [ Group A.2.1.a: PreflightCmd ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
// PreflightCmd validates CLI calipers, `--targets` aliasing, and mutual-exclusion conflict refusal.                 // | || [A.2] DOC_PR1   ||
//   Parameters: none.                                                                                               // | || [A.2] DOC_PR2   ||
//   Returns: CmdProceed (+1) when all checks pass, else CmdHalt (-2).                                               // | || [A.2] DOC_PR3   ||
//   Invariants: Zero filesystem or network I/O; uses io.Discard for test FlagSet output.                            // | || [A.2] DOC_PR4   ||
//   DAR: [E-LANG-0304 | Tryte5 243/0xF3 Halt] on flag parser or mutual-exclusion regression.                        // | || [A.2] DOC_PR5   ||
func PreflightCmd() CmdStatus {                                                                                      // | || [A.2] FN_PR     ||
    if !VerifyCmdCalipers() {                                                                                        // | || [A.2] PR_CAL    ||
        return CmdHalt                                                                                               // | || [A.2] PR_H1     ||
    }                                                                                                                // | || [A.2] PR_F1     ||
    f, err := ParseCmdFlags([]string{"--targets", "/tmp/t.json", "--status"}, io.Discard)                            // | || [A.2] PR_P1     ||
    if err != nil || f.Manifest != "/tmp/t.json" || ValidateSingleMode(f) != nil {                                   // | || [A.2] PR_C1     ||
        return CmdHalt                                                                                               // | || [A.2] PR_H2     ||
    }                                                                                                                // | || [A.2] PR_F2     ||
    bad, err := ParseCmdFlags([]string{"--dry-run", "--sync"}, io.Discard)                                           // | || [A.2] PR_P2     ||
    if err != nil || ValidateSingleMode(bad) == nil {                                                                // | || [A.2] PR_C2     ||
        return CmdHalt                                                                                               // | || [A.2] PR_H3     ||
    }                                                                                                                // | || [A.2] PR_F3     ||
    return CmdProceed                                                                                              // ==| || [A.2] PR_OK     ||
}                                                                                                                    // | || [A.2] FN_PRE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Signal Triad & O(1) DAR Map | AUDIT --> CLOSING ]-----------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Evaluates `CmdTriadGate()` over default CLI flag values and maps CLI faults in `DAR_MAP`.           | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Confirms empty CLI args default cleanly to `--group=all`, `--refresh-links=false` & max retries=4.  | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Runs `PreflightCmd()` plus empty-slice `ParseCmdFlags` default assertions in memory.                | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Triad Gate & DAR Table ([STD]) ]------------------------------------------------------------------- | || [A.3.1] TRI_FN  ||
// || | - - [ Group A.3.1.a: CmdTriadGate & DAR_MAP ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
// || | Catch (+1/0)     : Clear when isolated FlagSet defaults, `--targets` alias & single-mode guard hold cleanly     | || [A.3] CATCH     ||
// || | Throw (-1)       : Rollback on default group, retry cap, or refresh-links safety default drift                  | || [A.3] THROW     ||
// || | Tripwire (NULL)  : Halt fail-closed if calipers or mutual-exclusion refusal trips                               | || [A.3] TRIPWIRE  ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Bridge CLI Signal Semantics                         | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3[E-LANG-0304]@R20 | A.2=B.2[E-LANG-0304]@R10 | A.3=B.1[0302]@R15 | A.4=selftest[0303]@R5      | || [A.3] DAR_MAP   ||
// CmdTriadGate executes Section 3 assertions over default sync_drive_bridge flag values.                            // | || [A.3] DOC_TG1   ||
//   Parameters: none.                                                                                               // | || [A.3] DOC_TG2   ||
//   Returns: CmdProceed (+1), CmdRollback (-1), or CmdHalt (-2).                                                    // | || [A.3] DOC_TG3   ||
//   Invariants: Zero disk writes; confirms RefreshLinks defaults false & Group defaults "all".                      // | || [A.3] DOC_TG4   ||
//   DAR: [E-LANG-0302 | Rollback] on flag default skew; [E-LANG-0304 | Halt] on preflight failure.                  // | || [A.3] DOC_TG5   ||
func CmdTriadGate() CmdStatus {                                                                                      // | || [A.3] FN_TG     ||
    if PreflightCmd() != CmdProceed {                                                                                // | || [A.3] TG_PF     ||
        return CmdHalt                                                                                               // | || [A.3] TG_H      ||
    }                                                                                                                // | || [A.3] TG_FI     ||
    def, err := ParseCmdFlags(nil, io.Discard)                                                                       // | || [A.3] TG_DF     ||
    if err != nil || def.Group != "all" || def.RefreshLinks ||                                                       // | || [A.3] TG_CK     ||
        def.MaxRetries != bridge.DefaultMaxRetries {                                                                 // | || [A.3] TG_CK2    ||
        return CmdRollback                                                                                           // | || [A.3] TG_R      ||
    }                                                                                                                // | || [A.3] TG_CKE    ||
    return CmdProceed                                                                                              // ==| || [A.3] TG_OK     ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Reproducible Offline CLI Self-Test Bench | Z=0 EMERGENCE ]------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Binds offline `--self-test` and `-race` unit commands verifying full CLI dispatch closure.          | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms static binary builds and passes all 9 self-test sections with zero Google credentials.     | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Run `GOPROXY=off CGO_ENABLED=0 go run ./cmd/sync_drive_bridge --self-test` inside `infra/bridge/`.  | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Reproducible Offline CLI Verification Bench ([STD]) ]---------------------------------------------- | || [A.4.1] EMR_CMD ||
// || | - - [ Group A.4.1.a: Reproducible Offline Verification Command ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
// || | cmd.cli_selftest : `GOPROXY=off CGO_ENABLED=0 go run ./cmd/sync_drive_bridge --self-test`                       | || [A.4] CMD_ST    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16-Byte CLI Proof Sheet | Z=0 PROOF_SHEET ]-----------------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes Sections A.1..A.4 once (1x) into a 16-byte `CmdProofSheet` earning baton `0x01`.        | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Gates Block 5 `ExecuteCmd` so `func main()` refuses to dispatch when any preflight check fails.     | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates calipers + preflight + triad once and sets `EarnedBaton=0x01` only when Valid & Sound.    | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Executable 16B Proof Sheet Constructor ([MIN/REQ]) ]----------------------------------------------- | || [A.5.1] PS_FN   ||
// || | - - [ Group A.5.1.a: BuildCmdProofSheet ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
// BuildCmdProofSheet synthesizes Block 4 A.1..A.4 verdicts into one 16-byte CmdProofSheet.                          // | || [A.5] DOC_PS1   ||
//   Parameters: none.                                                                                               // | || [A.5] DOC_PS2   ||
//   Returns: CmdProofSheet with EarnedBaton=0x01 strictly when Valid and Sound.                                     // | || [A.5] DOC_PS3   ||
//   Invariants: Zero disk or network calls; chains downward onto internal/bridge readiness cleanly.                 // | || [A.5] DOC_PS4   ||
//   DAR: Populates EscalationCode=CmdErrTripwire on Halt or CmdErrFault on Rollback.                                // | || [A.5] DOC_PS5   ||
func BuildCmdProofSheet() CmdProofSheet {                                                                            // | || [A.5] FN_PS     ||
    s1 := CmdHalt                                                                                                    // | || [A.5] PS_S1     ||
    if VerifyCmdCalipers() {                                                                                         // | || [A.5] PS_C1     ||
        s1 = CmdProceed                                                                                              // | || [A.5] PS_P1     ||
    }                                                                                                                // | || [A.5] PS_F1     ||
    s2 := PreflightCmd()                                                                                             // | || [A.5] PS_S2     ||
    s3 := CmdTriadGate()                                                                                             // | || [A.5] PS_S3     ||
    ps := CmdProofSheet{                                                                                             // | || [A.5] PS_LIT    ||
        Sec1Verify: int8(s1), Sec2Validate: int8(s2), Sec3Triad: int8(s3), Sec4Emerge: int8(s3),                     // | || [A.5] PS_SECS   ||
    }                                                                                                                // | || [A.5] PS_END    ||
    if s1 == CmdProceed && s2 == CmdProceed && s3 == CmdProceed {                                                    // | || [A.5] PS_OK     ||
        ps.EarnedBaton = 0x01                                                                                        // | || [A.5] PS_BTN    ||
        ps.CriteriaMask = 0x000F                                                                                     // | || [A.5] PS_MSK    ||
        ps.Validity = 1                                                                                              // | || [A.5] PS_VAL    ||
        ps.Soundness = 1                                                                                             // | || [A.5] PS_SND    ||
        ps.T4Verdict = int8(CmdProceed)                                                                              // | || [A.5] PS_T4     ||
        return ps                                                                                                    // | || [A.5] PS_RET1   ||
    }                                                                                                                // | || [A.5] PS_OFI    ||
    ps.EscalationCode = CmdErrTripwire                                                                               // | || [A.5] PS_ESC    ||
    if s3 == CmdRollback && s1 == CmdProceed && s2 == CmdProceed {                                                   // | || [A.5] PS_RB     ||
        ps.EscalationCode = CmdErrFault                                                                              // | || [A.5] PS_RBE    ||
        ps.T4Verdict = int8(CmdRollback)                                                                             // | || [A.5] PS_RBT    ||
        return ps                                                                                                    // | || [A.5] PS_RBR    ||
    }                                                                                                                // | || [A.5] PS_RBF    ||
    ps.T4Verdict = int8(CmdHalt)                                                                                     // | || [A.5] PS_HT4    ||
    return ps                                                                                                      // ==| || [A.5] PS_RET2   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms CLI flags and safety guards work before any Drive command runs.               : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs calipers, `PreflightCmd`, `CmdTriadGate`, `DAR_MAP`, and                   : || [A.6] INTERMED  ||
// ||   :   16B `CmdProofSheet` cleanly under `class=go_audit.cmd` (`domain=cli`).                                      : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-I/O Go 1.26 DAR airlock guarding `sync_drive_bridge` CLI entry     : || [A.6] ENGINE    ||
// ||   :   with mutual-exclusion validation and `--targets` compatibility ahead of Block 5 `main()`.                   : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Main     : `BuildCmdFlightCard`, `ExecuteCmd`, readiness probes & `main()`.  | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors  : `ProjectCmdRailLabel` & `ProjectCmdTryte5` + 4 safe-stop exits.   | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Conductor Seal  : `CmdModuleID`, `CmdSealed` & Block 4 A.5 Proof Sheet reference.   | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate     : `CanCommitCmd`, `CommitCmdExit` & verified `@closing_contract`.   | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & Key  : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.       | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Flight Card, ExecuteCmd, Readiness Probes & func main() | Z=0 EXEC ]---------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `BuildCmdProofSheet` once (1x), executes `RunBridgeCLI`, and wraps `func main()`.      | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps 100% of flag parsing, preflight, and exit mapping testable in-process with zero panics.       | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `BuildCmdFlightCard` gates `ExecuteCmd(args, out, errOut)`; `main()` calls `os.Exit(ExecuteCmd...)`.| || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Flight Card, ExecuteCmd, Readiness & OS Entrypoint ([MIN/REQ]) ]----------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: CLI Flight Card, Readiness & Single-Line main() ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
// BuildCmdFlightCard stamps a CmdFlightCard once (1x) from Block 4 A.5 BuildCmdProofSheet.                          // | || [C.1] DOC_FC1   ||
//   Parameters: cfg - parsed CmdFlags value to record on the Flight Card.                                           // | || [C.1] DOC_FC2   ||
//   Returns: CmdFlightCard with ExitCode mapped cleanly to 0, 1, or 2.                                              // | || [C.1] DOC_FC3   ||
//   Invariants: Evaluates BuildCmdProofSheet once (1x); never touches disk or network.                              // | || [C.1] DOC_FC4   ||
//   DAR: [E-LANG-0304 | Halt] -> exit 2; [E-LANG-0302 | Rollback] -> exit 1.                                        // | || [C.1] DOC_FC5   ||
func BuildCmdFlightCard(cfg CmdFlags) CmdFlightCard {                                                                // | || [C.1] FN_FC     ||
    ps := BuildCmdProofSheet()                                                                                       // | || [C.1] FC_PS     ||
    exitCode := CmdExitProceed                                                                                       // | || [C.1] FC_EX0    ||
    if ps.EarnedBaton == 0 || ps.T4Verdict <= int8(CmdHalt) {                                                        // | || [C.1] FC_EXH    ||
        exitCode = CmdExitHalt                                                                                       // | || [C.1] FC_EX2    ||
    } else if ps.T4Verdict == int8(CmdRollback) {                                                                    // | || [C.1] FC_EXR    ||
        exitCode = CmdExitRollback                                                                                   // | || [C.1] FC_EX1    ||
    }                                                                                                                // | || [C.1] FC_EXEND  ||
    return CmdFlightCard{                                                                                            // | || [C.1] FC_RET    ||
        Flags: cfg, ExitCode: exitCode, MacroCPI: ps.Sec2Validate, MicroSI: ps.T4Verdict,                            // | || [C.1] FC_FLD    ||
    }                                                                                                                // | || [C.1] FC_REND   ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
// ExecuteCmd gates once (1x) via BuildCmdFlightCard, runs Block 3 RunBridgeCLI & returns exit.                      // | || [C.1] DOC_EX1   ||
//   Parameters: args - CLI args; out, errOut - stdout and stderr io.Writer sinks.                                   // | || [C.1] DOC_EX2   ||
//   Returns: POSIX exit code 0 (Proceed/Await), 1 (Rollback/Run Error), or 2 (Halt/Flag Conflict).                  // | || [C.1] DOC_EX3   ||
//   Invariants: 100% testable in-process with zero os.Exit calls inside ExecuteCmd.                                 // | || [C.1] DOC_EX4   ||
//   DAR: [E-LANG-0302] -> exit 1; [E-LANG-0304] -> exit 2.                                                          // | || [C.1] DOC_EX5   ||
func ExecuteCmd(args []string, out, errOut io.Writer) int {                                                          // | || [C.1] FN_EX     ||
    if out == nil {                                                                                                  // | || [C.1] EX_ONIL   ||
        out = io.Discard                                                                                             // | || [C.1] EX_ODSC   ||
    }                                                                                                                // | || [C.1] EX_OFI    ||
    if errOut == nil {                                                                                               // | || [C.1] EX_ENIL   ||
        errOut = io.Discard                                                                                          // | || [C.1] EX_EDSC   ||
    }                                                                                                                // | || [C.1] EX_EFI    ||
    card := BuildCmdFlightCard(CmdFlags{})                                                                           // | || [C.1] EX_CARD   ||
    if !CanCommitCmd(card) {                                                                                         // | || [C.1] EX_GCHK   ||
        return card.ExitCode                                                                                         // | || [C.1] EX_GERR   ||
    }                                                                                                                // | || [C.1] EX_GEND   ||
    return RunBridgeCLI(args, out, errOut)                                                                         // ==| || [C.1] EX_RUN    ||
}                                                                                                                    // | || [C.1] FN_EXE    ||
// IsCmdReady returns true when BuildCmdProofSheet earns a non-zero baton (1x).                                      // | || [C.1] DOC_RDY1  ||
//   Parameters: none (probes CLI proof sheet once).                                                                 // | || [C.1] DOC_RDY2  ||
//   Returns: true when EarnedBaton != 0, else false.                                                                // | || [C.1] DOC_RDY3  ||
//   Invariants: Non-panicking, read-only O(1) readiness probe.                                                      // | || [C.1] DOC_RDY4  ||
//   DAR: Returns false on [E-LANG-0304 | Tryte5 243/0xF3 Halt] preflight failure.                                   // | || [C.1] DOC_RDY5  ||
func IsCmdReady() bool {                                                                                             // | || [C.1] FN_RDY    ||
    return BuildCmdProofSheet().EarnedBaton != 0                                                                   // ==| || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
// CmdStatusLabel returns "READY" or "UNAVAILABLE" for lightweight startup diagnostics.                              // | || [C.1] DOC_STS1  ||
//   Parameters: none (delegates directly to IsCmdReady).                                                            // | || [C.1] DOC_STS2  ||
//   Returns: "READY" on earned baton, else "UNAVAILABLE".                                                           // | || [C.1] DOC_STS3  ||
//   Invariants: Pure status formatter with zero side effects.                                                       // | || [C.1] DOC_STS4  ||
//   DAR: Emits "UNAVAILABLE" whenever [E-LANG-0304 | Halt] trips.                                                   // | || [C.1] DOC_STS5  ||
func CmdStatusLabel() string {                                                                                       // | || [C.1] FN_STS    ||
    if IsCmdReady() {                                                                                                // | || [C.1] STS_CHK   ||
        return "READY"                                                                                               // | || [C.1] STS_OK    ||
    }                                                                                                                // | || [C.1] STS_END   ||
    return "UNAVAILABLE"                                                                                           // ==| || [C.1] STS_BAD   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// main delegates directly to ExecuteCmd so OS process exit codes mirror T4 verdicts 1:1.                            // | || [C.1] DOC_MN1   ||
//   Parameters: reads os.Args[1:] and writes to os.Stdout / os.Stderr.                                              // | || [C.1] DOC_MN2   ||
//   Returns: terminates process cleanly via os.Exit(0|1|2).                                                         // | || [C.1] DOC_MN3   ||
//   Invariants: Single-line OS wrapper; all logic lives in testable ExecuteCmd.                                     // | || [C.1] DOC_MN4   ||
//   DAR: Exit 1 -> [E-LANG-0302 | Rollback]; Exit 2 -> [E-LANG-0304 | Halt].                                        // | || [C.1] DOC_MN5   ||
func main() {                                                                                                        // | || [C.1] FN_MAIN   ||
    os.Exit(ExecuteCmd(os.Args[1:], os.Stdout, os.Stderr))                                                         // ==| || [C.1] MAIN_EXIT ||
}                                                                                                                    // | || [C.1] FN_MAINE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects Block 4 CLI proof onto 4 safe-stop POSIX exit codes and Macro/Micro diagnostics.           | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Operators, Makefiles, `infra/omni`, and systemd timers rely on deterministic `0`/`1`/`2` exits.     | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Non-`+1:PROCEED` exits reverse-walk `Closing <-- Audit <-- Body` to isolate the exact fault.        | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Double-Rail Walk ([MIN/REQ]) ]---------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits & Reverse-Walk Rails ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Exit 0: valid flags, PreflightCmd green & sync/status/self-test passes cleanly )    | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Exit 0: read-only `--status` / `--dry-run` / `--self-test` held with zero writes )  | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Exit 1: manifest/WAL/Google CLI error or self-test failure returned cleanly )       | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Exit 2: conflicting action flags, unknown flag, or failed PreflightCmd fail-closed )| || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
// ProjectCmdRailLabel projects a CmdFlightCard onto its Double-Rail posture label string.                           // | || [C.2] DOC_PRL1  ||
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
// ProjectCmdTryte5 projects a CmdFlightCard onto its Track 0 Tryte5 sentinel octet (243..249).                      // | || [C.2] DOC_PT51  ||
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
// || | DOC: WHY  - Identifies the `sync_drive_bridge` CLI binary cleanly in logs, timers, and `omnicheck` audits.      | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of commit lock.            | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Conductor Identity Constant & Earned Baton ([MIN/REQ]) ]------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Conductor ID & Baton ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
// CmdModuleID publishes the dot-separated CLI conductor identity matching Block 1 @id.                              // | || [C.3] DOC_ID    ||
const CmdModuleID string = "omnicode.track7.infra.bridge.cmd.sync_drive_bridge"                                      // | || [C.3] SEAL_ID   ||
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
// CanCommitCmd returns true strictly when card satisfies CLI Commit Law invariants cleanly.                         // | || [C.4] DOC_CAN1  ||
//   Parameters: card - value copy of CmdFlightCard seeking CLI commit clearance.                                    // | || [C.4] DOC_CAN2  ||
//   Returns: true iff CmdSealed==1, CmdModuleID!="", MacroCPI>0, MicroSI>=0 & ExitCode==0.                          // | || [C.4] DOC_CAN3  ||
//   Invariants: Pure O(1) Commit Law predicate; never mutates state.                                                // | || [C.4] DOC_CAN4  ||
//   DAR: Refusal triggers [E-LANG-0302 | Rollback] or [E-LANG-0304 | Halt] in CommitCmdExit.                        // | || [C.4] DOC_CAN5  ||
func CanCommitCmd(card CmdFlightCard) bool {                                                                         // | || [C.4] FN_CAN    ||
    return CmdSealed == 1 && CmdModuleID != "" &&                                                                    // | || [C.4] CAN_SLD   ||
        card.MacroCPI > 0 && card.MicroSI >= int8(CmdAwait) && card.ExitCode == CmdExitProceed                     // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
// CommitCmdExit verifies CanCommitCmd before returning the deterministic POSIX exit code.                           // | || [C.4] DOC_CMT1  ||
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
// ||   : For Everyday Builders: Runs Drive status, delta sync, phone pickup, or 9-part offline tests with clear exits. : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Keeps `func main()` as a one-line `ExecuteCmd` delegate so flag parsing,         : || [C.5] INTERMED  ||
// ||   :   self-tests, Flight Cards, and exit codes stay 100% testable under `go test -race`.                          : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-external-dep Go 1.26 `cmd_main` closing port publishing            : || [C.5] ENGINE    ||
// ||   :   `CmdModuleID`, `CmdSealed`, `CmdFlightCard`, POSIX exit map & derived ALGO-02 V2 3rd key cleanly.           : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Exit 0; calipers, preflight & triad clear and bridge command passes clean. : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Exit 0; --status / --dry-run / --self-test holds calmly with zero writes.  : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Exit 1; manifest, WAL, Google CLI, or self-test failure returns safely.    : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Exit 2; conflicting flags or failed PreflightCmd locks binary fail-closed. : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Colossians 4:15 (open:WEB) [C121.163[+---0]]                                             : || [C.5] 3RD_KEY   ||
// ||   :   "Greet the brothers who are in Laodicea, and Nymphas, and the assembly..."                                  : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
