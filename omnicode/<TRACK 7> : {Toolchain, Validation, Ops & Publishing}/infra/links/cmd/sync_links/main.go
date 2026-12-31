// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | TRACK 7 SYNC_LINKS CLI ENTRYPOINT      | [Z:+1] METADATA || [Z:+1] METADATA ||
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
// || | @file          <TRACK 7>/infra/links/cmd/sync_links/main.go                                                     | || [M.1] FILE      ||
// || | @id            omnicode.track7.infra.links.cmd.sync_links                                                       | || [M.2] ID        ||
// || | @group         track7.infra.links                                                                               | || [M.2] GROUP     ||
// || | @layer         Track 7 Layer 3 (Rank 3) - Static GitHub Atlas CLI Entrypoint (`sync_links`)                     | || [M.2] LAYER     ||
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
// || | @system        OmniCode Track 7 Static GitHub Visual Atlas & NotebookLM Links Builder (`infra/links`)           | || [M.4] SYSTEM    ||
// || | @role          Expose --check, --self-test & Deterministic .links/ Atlas Generation CLI                         | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rank 3 Infra Links CLI Binary)                    | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Go 1.26 stdlib-only | CGO_ENABLED=0 | static_binary                                  | || [M.5] PROFILE   ||
// || | @scale         O(N_tracked) CLI orchestrator invoking `internal/atlas` with deterministic exit codes            | || [M.5] SCALE     ||
// || | @format        go_cli_conductor                                                                                 | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> Option A 143+1 LF = 144 B                                 | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=1 | IDEAL=45 | MAX=4096                                                     | || [EXT] ENVELOPE  ||
// || | @tags          domain:cli class:go_metadata.cmd schema_tier:standard zero_deps:true                             | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: CLI flags + internal/atlas | out: stdout verdict + .links/ (write mode only)                 | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; 4-level Sub->Group).     | || [M.6] INVAR 1   ||
// || |                2. `--check` and `--self-test` never mutate live `.links/`; `--self-test` runs inside TempDir.   | || [M.6] INVAR 2   ||
// || |                3. Invoked cleanly by `make links-check`, `make links-sync`, `omni links` & `infra/bridge`.      | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Hosea 5:10                                                                                     : || [Z:-1] KJV (0)  ||
// ||   :   "The princes of Judah were like them that remove the bound: therefore I will pour out my wrath upon..."     : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Matthew 7:13                                                                                   : || [Z:-1] WEB (+1) ||
// ||   :   "Enter in by the narrow gate; for wide is the gate and broad is the way that leads to destruction..."       : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C91.49[-0+00]] (Hosea 5:10) | [C96.1[----0]] (Matthew 7:13) dual-witness                      : || [Z:-1] ANCHOR   ||
// ||   : @principle     Respecting landmarks and narrow gates keeps static links exact without drifting or leaking     : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:5ced456cbe7139be318566f3:01ecca8ff7befb633c5a23cea648062d80e898647ef8d901      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Runs one clear command to check or rebuild `.links/` GitHub maps cleanly without     : || [M.8] HUMAN     ||
// ||   :     risking private secrets or broken NotebookLM links.                                                       : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Provides `--check`, `--self-test`, and `--repo-root` CLI flags delegating      : || [M.8] INTERMED  ||
// ||   :     entirely to `omnicode/track7/infra/links/internal/atlas` with deterministic `+1:PROCEED` verdicts.        : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Sovereign Track 7 Go binary (`cmd/sync_links`) replacing legacy       : || [M.8] ENGINE    ||
// ||   :     `scripts/sync_links.go` under `make links-check`, `omni links`, and GitHub Actions CI parity checks.      : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=go_metadata.cmd | modules=10 | tags=24 | seal=V2 | no_leak=true                  : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, sync_links CLI contract & V2 witness locked; yielding Static Hemisphere X to Block 2.               : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | sync_links CLI Intake & Types     | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Main/Doc | O.2 Stdlib | O.3 Exit Pins | O.4 CLI PODs | O.5 Model | O.6 Gate     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & sync_links CLI Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]------------+ || [REQ] O.0 INDEX ||
// || | - [class]  go_opening.cmd : Zero-dep Go 1.26 CLI binary (`cmd/sync_links/main.go`) for static `.links/` atlas.  | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Main Package & Doc : Package doc comment + `package main` cleanly inside Block 2.          | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Stdlib Firewall    : Strictly Go stdlib (`flag`, `fmt`, `io`, `os`, ...) + `atlas`.        | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] CLI & Exit Pins    : Rev 5 & deterministic POSIX exit codes (`0`/`0`/`1`/`2`).             | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     CLI Card & Proof   : `CmdStatus`, `CmdFlags`, `CmdFlightCard` & 16B `CmdProofSheet` POD.   | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate: Everyday/Intermediate/Systems model + verified `@intake_posture`.     | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Main Package Declaration & GoDoc | Z=0 THRESHOLD ]-----------------------------------------------------+ || [O.1] PKG_DOC   ||
// || | DOC: WHAT - Declares `package main` with CLI GoDoc cleanly inside Block 2 (zero active preamble before B2).     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps CLI entrypoints cleanly separated from Block 1 metadata and Block 5 single-line `main()`.     | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses 4-space Option A framing (`0` hard tabs) and plain `//` GoDoc comments before right rails.     | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Executable Package Header ([MIN/REQ]) ]------------------------------------------------------------ | || [O.1.1] MAIN_PKG||
// || | - - [ Group O.1.1.a: Main Package GoDoc & Identifier ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
// Command sync_links builds or verifies OmniCode's deterministic RFC-3986 `.links/` visual atlas                    // | || [O.1] DOC_1     ||
// strictly in zero-dep Go 1.26 with read-only `--check` and offline temp-dir `--self-test` modes.                   // | || [O.1] DOC_2     ||
package main                                                                                                         // | || [O.1] PKG_MAIN  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-CGO & Zero-External-Dep CLI Import Firewall | Z=0 FIREWALL ]--------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Imports strictly Go stdlib CLI packages plus internal `atlas` package.                              | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates third-party CLI frameworks so `sync_links` compiles offline in milliseconds.             | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Writer injection (`io.Writer`) keeps every CLI output deterministic and testable in memory.         | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Library CLI Imports ([MIN/REQ]) ]--------------------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Stdlib-Only + Internal Atlas Import List ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
import (                                                                                                             // | || [O.2] IMP_OPEN  ||
    "errors"                                                                                                         // | || [O.2] IMP_ERR   ||
    "flag"                                                                                                           // | || [O.2] IMP_FLAG  ||
    "fmt"                                                                                                            // | || [O.2] IMP_FMT   ||
    "io"                                                                                                             // | || [O.2] IMP_IO    ||
    "os"                                                                                                             // | || [O.2] IMP_OS    ||
    "path/filepath"                                                                                                  // | || [O.2] IMP_PATH  ||
    "strings"                                                                                                        // | || [O.2] IMP_STR   ||
    "omnicode/track7/infra/links/internal/atlas"                                                                     // | || [O.2] IMP_ATL   ||
)                                                                                                                    // | || [O.2] IMP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable CLI Revision & POSIX Exit Pins | Z=0 PINS ]--------------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, POSIX exit codes (`0`/`0`/`1`/`2`) mapped 1:1 to T4 verdicts, and DAR error codes.     | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Lets `make links-check`, `omni links` & GitHub Actions read pass/drift/halt cleanly via exit code.  | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Verified statically by `VerifyCmdCalipers()` inside Block 4 before any CLI mode dispatches.         | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ABI Revision & Exit Code Constants ([MIN/REQ]) ]--------------------------------------------------- | || [O.3.1] CONSTS  ||
// || | - - [ Group O.3.1.a: CLI Exit Map & Error Pins ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
// CmdInterfaceRev locks the canonical OmniCode CLI ABI revision (Rev 5).                                            // | || [O.3] DOC_REV   ||
const CmdInterfaceRev uint32 = 5                                                                                   // ==| || [PIN] REV=5     ||
// CmdExitProceed is the POSIX exit code for +1:PROCEED (0).                                                         // | || [O.3] DOC_EP    ||
const CmdExitProceed int = 0                                                                                       // ==| || [EXIT] PROCEED  ||
// CmdExitAwait is the POSIX exit code for clean 0:AWAIT check/self-test pass (0).                                   // | || [O.3] DOC_EA    ||
const CmdExitAwait int = 0                                                                                           // | || [EXIT] AWAIT    ||
// CmdExitRollback is the POSIX exit code for -1:ROLLBACK drift or CLI flag failure (1).                             // | || [O.3] DOC_ER    ||
const CmdExitRollback int = 1                                                                                        // | || [EXIT] ROLLBACK ||
// CmdExitHalt is the POSIX exit code for NULL:HALT internal preflight tripwire (2).                                 // | || [O.3] DOC_EH    ||
const CmdExitHalt int = 2                                                                                            // | || [EXIT] HALT     ||
// CmdErrOk marks zero-error Track 7 CLI diagnostic code (0).                                                        // | || [O.3] DOC_E0    ||
const CmdErrOk uint16 = 0                                                                                            // | || [ERR] OK=0      ||
// CmdErrFault marks recoverable CLI drift/flag fault [E-LANG-0302] (1).                                             // | || [O.3] DOC_E1    ||
const CmdErrFault uint16 = 1                                                                                         // | || [ERR] FAULT=1   ||
// CmdErrTripwire marks fail-closed CLI preflight tripwire halt [E-LANG-0304] (2).                                   // | || [O.3] DOC_E2    ||
const CmdErrTripwire uint16 = 2                                                                                    // ==| || [ERR] TRIP=2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: CLI Quad-State Status, Flag Record & Flight Card | Z=0 ONTOLOGY ]--------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `CmdStatus`, `CmdFlags`, `CmdFlightCard`, 16B `CmdProofSheet` & `ErrCmdFault` sentinel.     | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps parsed CLI flags value-typed without mutating global `flag.CommandLine`.                      | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Flows cleanly from Block 3 `ParseCmdFlags` -> Block 4 Proof Sheet -> Block 5 `ExecuteCmd`.          | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: CLI T4 Enum, Parsed Flags & Flight Card ([STD]) ]-------------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: Value-Typed CLI Ontology ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
// CmdStatus models the four OmniCode T4 states (+1, 0, -1, -2/NULL) for CLI execution.                              // | || [O.4] DOC_ST    ||
type CmdStatus int8                                                                                                  // | || [O.4] ST_DEF    ||
const (                                                                                                              // | || [O.4] ST_OPEN   ||
    CmdProceed  CmdStatus = 1                                                                                      // ==| || [+1] PROCEED    ||
    CmdAwait    CmdStatus = 0                                                                                        // | || [0] AWAIT       ||
    CmdRollback CmdStatus = -1                                                                                       // | || [-1] ROLLBACK   ||
    CmdHalt     CmdStatus = -2                                                                                       // | || [NULL] HALT     ||
)                                                                                                                    // | || [O.4] ST_END    ||
// CmdFlags holds parsed non-global CLI options for sync_links cleanly.                                              // | || [O.4] DOC_FLG   ||
type CmdFlags struct {                                                                                               // | || [O.4] FLG_DEF   ||
    CheckOnly bool                                                                                                   // | || [POD] CHECK     ||
    SelfTest  bool                                                                                                   // | || [POD] SELF_TST  ||
    RepoRoot  string                                                                                                 // | || [POD] REPO_RT   ||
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
var ErrCmdFault = errors.New("sync_links cli validation failed")                                                     // | || [O.4] ERR_VAR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Exposes simple `--check` and `--self-test` options with clear exit codes.              : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Isolates `package main`, stdlib imports, POSIX exit codes, and `CmdFlags` inside : || [O.5] INTERMED  ||
// ||   :   Block 2 so Block 3 parses flags and runs `atlas` cleanly without global flag mutations.                     : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-external-dep Go 1.26 CLI conductor intake (`CGO_ENABLED=0`,        : || [O.5] ENGINE    ||
// ||   :   writer-injected) replacing legacy `scripts/sync_links.go` across Makefiles, `omni` & GitHub Actions CI.     : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=go_opening.cmd | wx_safe=true | zero_deps=true | cgo=false | python=false               : || [O.6] POSTURE   ||
// ||   : @intake_posture+ egress=false | read_only=false | no_leak=true | audience=tri                                 : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ schema_tier=standard | subsections=4 | groups=4                                              : || [O.6] POSTURE++ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | sync_links Flag Parser & Dispatcher       | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] ParseCmdFlags | [B.2] Offline SelfTest | [B.3] RunProtocol | [B.4] WHY       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] go_body.cmd : Pure flag-set parsing, offline TempDir self-test & writer-injected `.links/` dispatch.  | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   ParseCmdFlags    : Isolated `flag.NewFlagSet` (`--check`, `--self-test`, `--repo-root`).     | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> RunLinksSelfTest : Isolated `os.MkdirTemp` write + `--check` (`drift=0`) + drift detect.     | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   RunCmdProtocol   : Collects root + submodules, builds atlas & runs read-only check or write. | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Audience WHY : Pure CLI Body free of `func main()`, `os.Exit`, and `func Test*()`.       | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Isolated Flag-Set Parser | Z=0 FLAG_PARSE ]---------------------------------------------------+ || [B.1] PARSE     ||
// || | DOC: WHAT - Parses `args []string` with an isolated `flag.NewFlagSet` (`ContinueOnError`, `io.Discard`).        | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Never touches global `flag.CommandLine` or calls `os.Exit`, keeping CLI tests 100% `-race`-safe.    | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Supports `--check`, `--self-test`, and optional `--repo-root` cleanly.                              | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Non-Global FlagSet Parser ([MIN/REQ]) ]------------------------------------------------------------ | || [B.1.1] PARSE_FN||
// || | - - [ Group B.1.1.a: Safe CLI Argument Parser ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
// ParseCmdFlags parses sync_links CLI arguments without mutating global flag state or exiting.                      // | || [B.1] DOC_PF1   ||
//   Parameters: args - raw CLI argument slice (typically os.Args[1:]).                                              // | || [B.1] DOC_PF2   ||
//   Returns: (CmdFlags, nil) on clean parse, or (zero, err) on unknown or malformed flags.                          // | || [B.1] DOC_PF3   ||
//   Invariants: Isolated flag.NewFlagSet(ContinueOnError) with io.Discard; 100% -race-safe.                         // | || [B.1] DOC_PF4   ||
//   DAR: [E-LANG-0302 | Tryte5 244/0xF4 Rollback] mapped to CmdExitRollback (1).                                    // | || [B.1] DOC_PF5   ||
func ParseCmdFlags(args []string) (CmdFlags, error) {                                                                // | || [B.1] FN_PF     ||
    fs := flag.NewFlagSet("sync_links", flag.ContinueOnError)                                                        // | || [B.1] FS_NEW    ||
    fs.SetOutput(io.Discard)                                                                                         // | || [B.1] FS_OUT    ||
    checkOnly := fs.Bool("check", false, "verify .links/ matches live git index without writing")                    // | || [B.1] FLG_CHK   ||
    selfTest := fs.Bool("self-test", false, "run isolated TempDir self-test")                                        // | || [B.1] FLG_ST    ||
    repoRoot := fs.String("repo-root", "", "optional repository root override")                                      // | || [B.1] FLG_RR    ||
    if err := fs.Parse(args); err != nil {                                                                           // | || [B.1] FS_PRS    ||
        return CmdFlags{}, err                                                                                       // | || [B.1] FS_ERR    ||
    }                                                                                                                // | || [B.1] FS_FI     ||
    return CmdFlags{CheckOnly: *checkOnly, SelfTest: *selfTest, RepoRoot: *repoRoot}, nil                            // | || [B.1] PF_RET    ||
}                                                                                                                    // | || [B.1] FN_PFE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Offline Isolated TempDir Self-Test Harness | Z=0 SELF_TEST ]--------------------------------+ || [B.2] SELFTEST  ||
// || | DOC: WHAT - Runs synthetic RFC-3986, quarantine, batch chunking, write & `--check` drift checks in TempDir.     | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Certifies full `infra/links` functionality offline with zero writes to live `.links/`.              | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Creates an `os.MkdirTemp` directory, writes a synthetic atlas, checks `drift==0`, perturbs, checks. | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Isolated TempDir Self-Test Runner ([MIN/REQ]) ]---------------------------------------------------- | || [B.2.1] ST_FN   ||
// || | - - [ Group B.2.1.a: RunLinksSelfTest ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
// RunLinksSelfTest exercises encoding, quarantine, atlas build, and SyncOrCheck inside TempDir.                     // | || [B.2] DOC_ST1   ||
//   Parameters: out - writer receiving diagnostic pass receipt.                                                     // | || [B.2] DOC_ST2   ||
//   Returns: nil on full pass, or descriptive error on any regression.                                              // | || [B.2] DOC_ST3   ||
//   Invariants: Never touches live repository `.links/`; removes temporary directory via defer.                     // | || [B.2] DOC_ST4   ||
//   DAR: [E-LANG-0302 | Rollback] on self-test failure.                                                             // | || [B.2] DOC_ST5   ||
func RunLinksSelfTest(out io.Writer) error {                                                                         // | || [B.2] FN_ST     ||
    if !atlas.IsTypesReady() || !atlas.IsCollectReady() || !atlas.IsRenderReady() {                                  // | || [B.2] ST_RDY    ||
        return errors.New("atlas internal readiness probe failed")                                                   // | || [B.2] ST_RE     ||
    }                                                                                                                // | || [B.2] ST_RFI    ||
    tmpDir, err := os.MkdirTemp("", "omni-links-selftest-*")                                                         // | || [B.2] ST_MK     ||
    if err != nil {                                                                                                  // | || [B.2] ST_MKE    ||
        return err                                                                                                   // | || [B.2] ST_MKR    ||
    }                                                                                                                // | || [B.2] ST_MKF    ||
    defer os.RemoveAll(tmpDir)                                                                                       // | || [B.2] ST_CLN    ||
    entries := []atlas.FileEntry{                                                                                    // | || [B.2] ST_ENT    ||
        {                                                                                                            // | || [B.2] ST_E1O    ||
            RepoOwner: atlas.RepoOwner, RepoName: atlas.RepoName, Branch: atlas.RepoBranch,                          // | || [B.2] ST_E1A    ||
            RelPath: "README.md", RawURL: atlas.MakeRawURL(atlas.RepoOwner, atlas.RepoName,                          // | || [B.2] ST_E1B    ||
                atlas.RepoBranch, "README.md"),                                                                      // | || [B.2] ST_E1C    ||
            BlobURL: atlas.MakeBlobURL(                                                                              // | || [B.2] ST_E1D0   ||
                atlas.RepoOwner, atlas.RepoName, atlas.RepoBranch, "README.md"),                                     // | || [B.2] ST_E1D    ||
            Bytes: 64, Lines: 4,                                                                                     // | || [B.2] ST_E1E    ||
        },                                                                                                           // | || [B.2] ST_E1C2   ||
        {                                                                                                            // | || [B.2] ST_E2O    ||
            RepoOwner: atlas.RepoOwner, RepoName: atlas.RepoName, Branch: atlas.RepoBranch,                          // | || [B.2] ST_E2A    ||
            RelPath: atlas.Track7Prefix + "infra/links/go.mod",                                                      // | || [B.2] ST_E2B    ||
            RawURL: atlas.MakeRawURL(atlas.RepoOwner, atlas.RepoName, atlas.RepoBranch,                              // | || [B.2] ST_E2C    ||
                atlas.Track7Prefix+"infra/links/go.mod"),                                                            // | || [B.2] ST_E2D    ||
            BlobURL: atlas.MakeBlobURL(atlas.RepoOwner, atlas.RepoName, atlas.RepoBranch,                            // | || [B.2] ST_E2E    ||
                atlas.Track7Prefix+"infra/links/go.mod"),                                                            // | || [B.2] ST_E2F    ||
            Bytes: 128, Lines: 8,                                                                                    // | || [B.2] ST_E2G    ||
        },                                                                                                           // | || [B.2] ST_E2C2   ||
    }                                                                                                                // | || [B.2] ST_ENTE   ||
    res, err := atlas.BuildAtlasFiles(entries, nil, nil, "fn0000000000", "tl0000000000")                             // | || [B.2] ST_BLD    ||
    if err != nil {                                                                                                  // | || [B.2] ST_BE     ||
        return err                                                                                                   // | || [B.2] ST_BR     ||
    }                                                                                                                // | || [B.2] ST_BFI    ||
    if _, err := atlas.SyncOrCheck(tmpDir, res.Files, false, io.Discard); err != nil {                               // | || [B.2] ST_WR     ||
        return err                                                                                                   // | || [B.2] ST_WRE    ||
    }                                                                                                                // | || [B.2] ST_WFI    ||
    drift0, err := atlas.SyncOrCheck(tmpDir, res.Files, true, io.Discard)                                            // | || [B.2] ST_CK0    ||
    if err != nil || drift0 != 0 {                                                                                   // | || [B.2] ST_C0E    ||
        return fmt.Errorf("expected 0 drift after clean write, got %d (err=%v)", drift0, err)                        // | || [B.2] ST_C0R    ||
    }                                                                                                                // | || [B.2] ST_C0F    ||
    driftPath := filepath.Join(tmpDir, "README.md")                                                                  // | || [B.2] ST_DRP    ||
    if err := os.WriteFile(driftPath, []byte("drift\n"), 0o644); err != nil {                                        // | || [B.2] ST_DRT    ||
        return err                                                                                                   // | || [B.2] ST_DRE    ||
    }                                                                                                                // | || [B.2] ST_DRF    ||
    drift1, err := atlas.SyncOrCheck(tmpDir, res.Files, true, io.Discard)                                            // | || [B.2] ST_CK1    ||
    if err != nil || drift1 != 1 {                                                                                   // | || [B.2] ST_C1E    ||
        return fmt.Errorf("expected drift=1 after edit, got %d (err=%v)", drift1, err)                               // | || [B.2] ST_C1R    ||
    }                                                                                                                // | || [B.2] ST_C1F    ||
    _, _ = fmt.Fprintf(out, "SYNC_LINKS [self-test] files=%d batches=%d "+                                           // | || [B.2] ST_MSG1   ||
        "drift_detect=1 VERDICT: +1:PROCEED\n", len(res.Files), res.BatchCount)                                      // | || [B.2] ST_MSG2   ||
    return nil                                                                                                       // | || [B.2] ST_OK     ||
}                                                                                                                    // | || [B.2] FN_STE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Writer-Injected CLI Protocol Dispatcher | Z=0 DISPATCH ]--------------------------------------+ || [B.3] DISPATCH  ||
// || | DOC: WHAT - Resolves repo root, collects root + submodules, builds atlas & runs read-only check or sync write.  | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps all stdout/stderr injectable and preserves exact `SYNC_LINKS` verdict line grammar.           | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Returns POSIX exit code (`0`/`1`) cleanly without invoking `os.Exit` inside Block 3.                | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: CLI Protocol Execution Engine ([MIN/REQ]) ]-------------------------------------------------------- | || [B.3.1] RUN_FN  ||
// || | - - [ Group B.3.1.a: RunCmdProtocol ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
// RunCmdProtocol executes sync_links using parsed CmdFlags and injectable stdout/stderr writers.                    // | || [B.3] DOC_RP1   ||
//   Parameters: cfg - parsed CmdFlags; out, errOut - output writers.                                                // | || [B.3] DOC_RP2   ||
//   Returns: POSIX exit code (CmdExitProceed on pass, CmdExitRollback on drift or error).                           // | || [B.3] DOC_RP3   ||
//   Invariants: Never writes live `.links/` when cfg.CheckOnly or cfg.SelfTest is true.                             // | || [B.3] DOC_RP4   ||
//   DAR: [E-LANG-0302 | Rollback] mapped to CmdExitRollback (1).                                                    // | || [B.3] DOC_RP5   ||
func RunCmdProtocol(cfg CmdFlags, out, errOut io.Writer) int {                                                       // | || [B.3] FN_RP     ||
    if cfg.SelfTest {                                                                                                // | || [B.3] RP_ST     ||
        if err := RunLinksSelfTest(out); err != nil {                                                                // | || [B.3] RP_STR    ||
            _, _ = fmt.Fprintf(errOut, "[ERR ] self-test: %v\n", err)                                                // | || [B.3] RP_STE    ||
            return CmdExitRollback                                                                                   // | || [B.3] RP_ST1    ||
        }                                                                                                            // | || [B.3] RP_STF    ||
        return CmdExitProceed                                                                                        // | || [B.3] RP_ST0    ||
    }                                                                                                                // | || [B.3] RP_STFI   ||
    repoRoot := strings.TrimSpace(cfg.RepoRoot)                                                                      // | || [B.3] RP_RR0    ||
    if repoRoot == "" {                                                                                              // | || [B.3] RP_RRE    ||
        cwd, err := os.Getwd()                                                                                       // | || [B.3] RP_CWD    ||
        if err != nil {                                                                                              // | || [B.3] RP_CWDE   ||
            _, _ = fmt.Fprintf(errOut, "[ERR ] getwd: %v\n", err)                                                    // | || [B.3] RP_CWD1   ||
            return CmdExitRollback                                                                                   // | || [B.3] RP_CWD2   ||
        }                                                                                                            // | || [B.3] RP_CWDF   ||
        rawRoot, err := atlas.RunGit(cwd, "rev-parse", "--show-toplevel")                                            // | || [B.3] RP_TOP    ||
        if err != nil {                                                                                              // | || [B.3] RP_TOPE   ||
            _, _ = fmt.Fprintf(errOut, "[ERR ] not inside git repo: %v\n", err)                                      // | || [B.3] RP_TOP1   ||
            return CmdExitRollback                                                                                   // | || [B.3] RP_TOP2   ||
        }                                                                                                            // | || [B.3] RP_TOPF   ||
        repoRoot = strings.TrimSpace(rawRoot)                                                                        // | || [B.3] RP_RRS    ||
    }                                                                                                                // | || [B.3] RP_RRF    ||
    rootFiles, err := atlas.CollectRepoFiles(                                                                        // | || [B.3] RP_CRF0   ||
        repoRoot, atlas.RepoOwner, atlas.RepoName, atlas.RepoBranch, true)                                           // | || [B.3] RP_CRF    ||
    if err != nil {                                                                                                  // | || [B.3] RP_CRFE   ||
        _, _ = fmt.Fprintf(errOut, "[ERR ] collect root files: %v\n", err)                                           // | || [B.3] RP_CRF1   ||
        return CmdExitRollback                                                                                       // | || [B.3] RP_CRF2   ||
    }                                                                                                                // | || [B.3] RP_CRFF   ||
    fnDir := filepath.Join(repoRoot, "FaithNet")                                                                     // | || [B.3] RP_FND    ||
    tlDir := filepath.Join(repoRoot, "Tenebris-and-Lux")                                                             // | || [B.3] RP_TLD    ||
    fnFiles, err := atlas.CollectRepoFiles(fnDir, atlas.FaithNetOwner, atlas.FaithNetName,                           // | || [B.3] RP_FN1    ||
        atlas.FaithNetBranch, false)                                                                                 // | || [B.3] RP_FN2    ||
    if err != nil {                                                                                                  // | || [B.3] RP_FNE    ||
        _, _ = fmt.Fprintf(errOut, "[ERR ] collect FaithNet files: %v\n", err)                                       // | || [B.3] RP_FN3    ||
        return CmdExitRollback                                                                                       // | || [B.3] RP_FN4    ||
    }                                                                                                                // | || [B.3] RP_FNF    ||
    tlFiles, err := atlas.CollectRepoFiles(tlDir, atlas.TenebrisOwner, atlas.TenebrisName,                           // | || [B.3] RP_TL1    ||
        atlas.TenebrisBranch, false)                                                                                 // | || [B.3] RP_TL2    ||
    if err != nil {                                                                                                  // | || [B.3] RP_TLE    ||
        _, _ = fmt.Fprintf(errOut, "[ERR ] collect Tenebris-and-Lux files: %v\n", err)                               // | || [B.3] RP_TL3    ||
        return CmdExitRollback                                                                                       // | || [B.3] RP_TL4    ||
    }                                                                                                                // | || [B.3] RP_TLF    ||
    fnSHARaw, _ := atlas.RunGit(fnDir, "rev-parse", "--short=12", "HEAD")                                            // | || [B.3] RP_FNS    ||
    tlSHARaw, _ := atlas.RunGit(tlDir, "rev-parse", "--short=12", "HEAD")                                            // | || [B.3] RP_TLS    ||
    res, err := atlas.BuildAtlasFiles(rootFiles, fnFiles, tlFiles,                                                   // | || [B.3] RP_BLD1   ||
        strings.TrimSpace(fnSHARaw), strings.TrimSpace(tlSHARaw))                                                    // | || [B.3] RP_BLD2   ||
    if err != nil {                                                                                                  // | || [B.3] RP_BE     ||
        _, _ = fmt.Fprintf(errOut, "[ERR ] build atlas: %v\n", err)                                                  // | || [B.3] RP_BE1    ||
        return CmdExitRollback                                                                                       // | || [B.3] RP_BE2    ||
    }                                                                                                                // | || [B.3] RP_BF     ||
    linksDir := filepath.Join(repoRoot, ".links")                                                                    // | || [B.3] RP_LD     ||
    drift, err := atlas.SyncOrCheck(linksDir, res.Files, cfg.CheckOnly, errOut)                                      // | || [B.3] RP_SC     ||
    if err != nil {                                                                                                  // | || [B.3] RP_SCE    ||
        _, _ = fmt.Fprintf(errOut, "[ERR ] sync .links/: %v\n", err)                                                 // | || [B.3] RP_SC1    ||
        return CmdExitRollback                                                                                       // | || [B.3] RP_SC2    ||
    }                                                                                                                // | || [B.3] RP_SCF    ||
    if cfg.CheckOnly {                                                                                               // | || [B.3] RP_CO     ||
        if drift > 0 {                                                                                               // | || [B.3] RP_DR     ||
            _, _ = fmt.Fprintf(errOut, "SYNC_LINKS [check] files=%d drift=%d "+                                      // | || [B.3] RP_DR1    ||
                "VERDICT: -1:ROLLBACK\n", len(res.Files), drift)                                                     // | || [B.3] RP_DR2    ||
            return CmdExitRollback                                                                                   // | || [B.3] RP_DR3    ||
        }                                                                                                            // | || [B.3] RP_DRF    ||
        _, _ = fmt.Fprintf(out, "SYNC_LINKS [check] files=%d tracked=%d utf8=%d "+                                   // | || [B.3] RP_OK1    ||
            "batches=%d drift=0 VERDICT: +1:PROCEED\n",                                                              // | || [B.3] RP_OK2A   ||
            len(res.Files), res.TrackedCount, res.UTF8Count, res.BatchCount)                                         // | || [B.3] RP_OK2    ||
        return CmdExitProceed                                                                                        // | || [B.3] RP_OK4    ||
    }                                                                                                                // | || [B.3] RP_COF    ||
    _, _ = fmt.Fprintf(out, "SYNC_LINKS [write] files=%d tracked=%d utf8=%d empty_stubs=%d ",                        // | || [B.3] RP_W1     ||
        len(res.Files), res.TrackedCount, res.UTF8Count, res.EmptyCount)                                             // | || [B.3] RP_W2     ||
    _, _ = fmt.Fprintf(out, "binaries=%d cleanroom=%d batches=%d VERDICT: +1:PROCEED\n",                             // | || [B.3] RP_W3     ||
        res.BinaryCount, res.CleanCount, res.BatchCount)                                                             // | || [B.3] RP_W4     ||
    return CmdExitProceed                                                                                            // | || [B.3] RP_RET    ||
}                                                                                                                    // | || [B.3] FN_RPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Runs `--self-test`, `--check`, or atlas refresh cleanly with honest exit statuses.     : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Separates isolated flag parsing, TempDir self-test, and full atlas execution     : || [B.4] INTERMED  ||
// ||   :   cleanly without `os.Exit` or global flag side effects.                                                      : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-external-dep Go 1.26 `go_body.cmd` preserving 1:1 `SYNC_LINKS`     : || [B.4] ENGINE    ||
// ||   :   verdict lines for `make links-check`, `omni links`, `infra/bridge` & GitHub Actions CI.                     : || [B.4] ENGINE+   ||
// ||   : @body_contract class=go_body.cmd | archetype=operational | subsystems=3 | zero_deps=true | cgo=false          : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=3 | groups=3                 : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | sync_links CLI QA Bench | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & sync_links CLI 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]--------------+ || [A.0] QA_INDEX  ||
// || | - [class] go_audit.cmd : Zero-I/O CLI calipers, flag-parse preflight, Signal Triad & 16B `CmdProofSheet`.       | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : `VerifyCmdCalipers()` checking Rev 5, exit map `0/0/1/2` & `atlas` seals.    | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `PreflightCmd()` proving valid flags parse & unknown flags fail closed.      | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `CmdTriadGate()` + 4-Signal Quad + `DAR_MAP` fault repair table.             | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Bench Cmds  : Reproducible offline `go run ./cmd/sync_links --self-test` & `-race` suite.  | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : `BuildCmdProofSheet()` 16B POD earning baton `0x08` when Valid & Sound.      | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`domain=cli`).                         | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED (0) | 0:AWAIT (0) | -1:ROLLBACK (1) | NULL:HALT (2).                                   | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (CLI Caliper Bounds) | Z=0 CALIBERS ]---------------------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Verifies `CmdInterfaceRev == 5`, exit codes `0/0/1/2` & lower `atlas` package seals (`1`).          | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures CLI exit codes and downward `atlas` packages hold before parsing user arguments.            | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Pure O(1) predicate returning `true` iff all CLI pins and downward seals hold.                      | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Always Pass Caliper Verifier ([MIN/REQ]) ]--------------------------------------------------------- | || [A.1.1] CAL_FN  ||
// || | - - [ Group A.1.1.a: VerifyCmdCalipers ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
// VerifyCmdCalipers checks Block 2 CLI exit pins and downward atlas seals cleanly.                                  // | || [A.1] DOC_VC1   ||
//   Parameters: none.                                                                                               // | || [A.1] DOC_VC2   ||
//   Returns: true when CLI constants and all 3 atlas seals hold.                                                    // | || [A.1] DOC_VC3   ||
//   Invariants: Pure O(1) check; zero allocations.                                                                  // | || [A.1] DOC_VC4   ||
//   DAR: [E-LANG-0304 | Tryte5 243/0xF3 Halt] on caliper mismatch.                                                  // | || [A.1] DOC_VC5   ||
func VerifyCmdCalipers() bool {                                                                                      // | || [A.1] FN_VC     ||
    return CmdInterfaceRev == 5 && CmdExitProceed >= 0 && CmdExitHalt <= 2 &&                                        // | || [A.1] VC_1A     ||
        CmdExitProceed == 0 && CmdExitRollback == 1 && CmdExitHalt == 2 &&                                           // | || [A.1] VC_1      ||
        atlas.TypesSealed == 1 && atlas.CollectSealed == 1 && atlas.RenderSealed == 1                              // ==| || [A.1] VC_2      ||
}                                                                                                                    // | || [A.1] FN_VCE    ||
// || | Bounds   : min/max/parity calipers verified non-destructively (exit=0..2, rev=5, zero disk writes)              | || [A.1] BOUNDS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Flag Parser & Readiness Self-Audit) | Z=0 VALIDATION ]--------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies `--check` parses cleanly, unknown flags reject fail-closed, and all 3 `atlas` gates pass.  | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Stops malformed CLI builds before touching live Git or `.links/` directories.                       | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive `PreflightCmd()` exercising `ParseCmdFlags` in memory with zero disk I/O.           | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive CLI Preflight ([MIN/REQ]) ]-------------------------------------------------------- | || [A.2.1] PRE_FN  ||
// || | - - [ Group A.2.1.a: PreflightCmd ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
// PreflightCmd verifies flag parsing, unknown-flag rejection & downward atlas readiness.                            // | || [A.2] DOC_PC1   ||
//   Parameters: none (pure in-memory checks).                                                                       // | || [A.2] DOC_PC2   ||
//   Returns: CmdProceed (+1) when all CLI checks clear, else CmdHalt (-2).                                          // | || [A.2] DOC_PC3   ||
//   Invariants: Zero filesystem I/O; zero global flag mutations.                                                    // | || [A.2] DOC_PC4   ||
//   DAR: [E-LANG-0304 | Tryte5 243/0xF3 Halt] on flag parser or atlas readiness failure.                            // | || [A.2] DOC_PC5   ||
func PreflightCmd() CmdStatus {                                                                                      // | || [A.2] FN_PC     ||
    if !VerifyCmdCalipers() || !atlas.IsTypesReady() ||                                                              // | || [A.2] PC_CAL0   ||
        !atlas.IsCollectReady() || !atlas.IsRenderReady() {                                                          // | || [A.2] PC_CAL    ||
        return CmdHalt                                                                                               // | || [A.2] PC_H1     ||
    }                                                                                                                // | || [A.2] PC_F1     ||
    parsed, err := ParseCmdFlags([]string{"--check"})                                                                // | || [A.2] PC_OKP    ||
    if err != nil || !parsed.CheckOnly {                                                                             // | || [A.2] PC_OKC    ||
        return CmdHalt                                                                                               // | || [A.2] PC_H2     ||
    }                                                                                                                // | || [A.2] PC_F2     ||
    if _, badErr := ParseCmdFlags([]string{"--unknown-invalid-flag"}); badErr == nil {                               // | || [A.2] PC_BAD    ||
        return CmdHalt                                                                                               // | || [A.2] PC_H3     ||
    }                                                                                                                // | || [A.2] PC_F3     ||
    return CmdProceed                                                                                              // ==| || [A.2] PC_OK     ||
}                                                                                                                    // | || [A.2] FN_PCE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Signal Triad & O(1) DAR Map | AUDIT --> CLOSING ]-----------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Evaluates Signal Triad (`CmdTriadGate`) and maps CLI faults to repair rooms in `DAR_MAP`.           | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Distinguishes malformed CLI arguments (`1`) from broken binary invariants (`2`) cleanly.            | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Runs `PreflightCmd()` and checks `--self-test` flag parsing cleanly.                                | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Triad Gate & DAR Table ([STD]) ]------------------------------------------------------------------- | || [A.3.1] TRI_FN  ||
// || | - - [ Group A.3.1.a: CmdTriadGate & DAR_MAP ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
// || | Catch (+1/0)     : Clear when `--check` / `--self-test` parse and downward `atlas` preflight passes             | || [A.3] CATCH     ||
// || | Throw (-1)       : Rollback on invalid user flags or `.links/` parity drift (`exit 1`)                          | || [A.3] THROW     ||
// || | Tripwire (NULL)  : Halt fail-closed (`exit 2`) if CLI calipers or atlas readiness breaks                        | || [A.3] TRIPWIRE  ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State CLI Signal Semantics                                | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3[E-LANG-0304]@R20 | A.2=B.1[E-LANG-0304]@R10 | A.3=B.1[0302]@R15 | A.4=B.2[0303]@R5           | || [A.3] DAR_MAP   ||
// CmdTriadGate evaluates Section 3 assertions over CLI flags and preflight readiness.                               // | || [A.3] DOC_TG1   ||
//   Parameters: none.                                                                                               // | || [A.3] DOC_TG2   ||
//   Returns: CmdProceed (+1), CmdRollback (-1), or CmdHalt (-2).                                                    // | || [A.3] DOC_TG3   ||
//   Invariants: Zero side effects; verifies --self-test flag parses cleanly.                                        // | || [A.3] DOC_TG4   ||
//   DAR: [E-LANG-0302 | Rollback] on flag drift; [E-LANG-0304 | Halt] on preflight failure.                         // | || [A.3] DOC_TG5   ||
func CmdTriadGate() CmdStatus {                                                                                      // | || [A.3] FN_TG     ||
    if PreflightCmd() != CmdProceed {                                                                                // | || [A.3] TG_CHK    ||
        return CmdHalt                                                                                               // | || [A.3] TG_H      ||
    }                                                                                                                // | || [A.3] TG_FI     ||
    st, err := ParseCmdFlags([]string{"--self-test"})                                                                // | || [A.3] TG_ST     ||
    if err != nil || !st.SelfTest {                                                                                  // | || [A.3] TG_ERR    ||
        return CmdRollback                                                                                           // | || [A.3] TG_R      ||
    }                                                                                                                // | || [A.3] TG_EFI    ||
    return CmdProceed                                                                                              // ==| || [A.3] TG_OK     ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Offline Self-Test & Race Bench | Z=0 EMERGENCE ]----------------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Specifies reproducible offline CLI verification commands (`--self-test` & `-race` unit tests).      | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms end-to-end binary execution without touching live `.links/`.                               | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Run `go run ./cmd/sync_links --self-test` and `go test -count=1 -race ./tests/...`.                 | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Reproducible CLI Verification Bench ([STD]) ]------------------------------------------------------ | || [A.4.1] EMR_CMD ||
// || | - - [ Group A.4.1.a: Offline CLI & Race Commands ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
// || | cmd.cli_verify   : `GOPROXY=off CGO_ENABLED=0 go run ./cmd/sync_links --self-test`                              | || [A.4] CMD_CLI   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16-Byte Proof Sheet | Z=0 PROOF_SHEET ]---------------------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes Sections A.1..A.4 once (1x) into a 16-byte `CmdProofSheet` earning baton `0x08`.        | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Gates `ExecuteCmd` in Block 5 so no CLI run begins on broken calipers or unready `atlas` packages.  | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates calipers + preflight + triad once and sets `EarnedBaton=0x08` only when Valid & Sound.    | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Executable 16B Proof Sheet Constructor ([MIN/REQ]) ]----------------------------------------------- | || [A.5.1] PS_FN   ||
// || | - - [ Group A.5.1.a: BuildCmdProofSheet ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
// BuildCmdProofSheet synthesizes Block 4 A.1..A.4 verdicts into one 16-byte CmdProofSheet.                          // | || [A.5] DOC_PS1   ||
//   Parameters: none.                                                                                               // | || [A.5] DOC_PS2   ||
//   Returns: CmdProofSheet with EarnedBaton=0x08 strictly when Valid and Sound.                                     // | || [A.5] DOC_PS3   ||
//   Invariants: Zero filesystem writes; 1x evaluation before Block 5 ExecuteCmd.                                    // | || [A.5] DOC_PS4   ||
//   DAR: Populates EscalationCode=CmdErrTripwire on Halt.                                                           // | || [A.5] DOC_PS5   ||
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
        ps.EarnedBaton = 0x08                                                                                        // | || [A.5] PS_BTN    ||
        ps.CriteriaMask = 0x000F                                                                                     // | || [A.5] PS_MSK    ||
        ps.Validity = 1                                                                                              // | || [A.5] PS_VAL    ||
        ps.Soundness = 1                                                                                             // | || [A.5] PS_SND    ||
        ps.T4Verdict = int8(CmdProceed)                                                                              // | || [A.5] PS_T4     ||
        return ps                                                                                                    // | || [A.5] PS_RET1   ||
    }                                                                                                                // | || [A.5] PS_OFI    ||
    ps.EscalationCode = CmdErrTripwire                                                                               // | || [A.5] PS_ESC    ||
    ps.T4Verdict = int8(CmdHalt)                                                                                     // | || [A.5] PS_HT4    ||
    return ps                                                                                                        // | || [A.5] PS_RET2   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Checks command flags and internal safety gates before scanning any Git repo.           : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs CLI calipers, `PreflightCmd`, `CmdTriadGate`, `DAR_MAP`, and 16B           : || [A.6] INTERMED  ||
// ||   :   `CmdProofSheet` cleanly under `class=go_audit.cmd` (`domain=cli`).                                          : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-I/O Go 1.26 CLI airlock chaining downward onto all 3 `atlas`       : || [A.6] ENGINE    ||
// ||   :   packages before releasing baton `0x08` into Block 5 `ExecuteCmd` & `func main()`.                           : || [A.6] ENGINE+   ||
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
// || | DOC: WHAT - Runs Block 4 `BuildCmdProofSheet` once (1x), executes `RunCmdProtocol`, and wraps `func main()`.    | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps 100% of flag parsing, preflight, and exit mapping testable in-process with zero panics.       | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `BuildCmdFlightCard` gates `ExecuteCmd(args, out, errOut)`; `main()` calls `os.Exit(ExecuteCmd...)`.| || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Flight Card, ExecuteCmd, Readiness & OS Entrypoint ([MIN/REQ]) ]----------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: CLI Flight Card, Readiness & Single-Line main() ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
// BuildCmdFlightCard stamps a CmdFlightCard once (1x) from Block 4 A.5 BuildCmdProofSheet.                          // | || [C.1] DOC_FC1   ||
//   Parameters: cfg - parsed CmdFlags from ParseCmdFlags.                                                           // | || [C.1] DOC_FC2   ||
//   Returns: CmdFlightCard with ExitCode mapped cleanly to 0, 1, or 2.                                              // | || [C.1] DOC_FC3   ||
//   Invariants: Evaluates BuildCmdProofSheet once (1x); never touches disk.                                         // | || [C.1] DOC_FC4   ||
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
// ExecuteCmd parses args, gates once (1x) via BuildCmdFlightCard, runs Block 3 & returns exit.                      // | || [C.1] DOC_EX1   ||
//   Parameters: args - CLI args; out, errOut - stdout and stderr io.Writer sinks.                                   // | || [C.1] DOC_EX2   ||
//   Returns: POSIX exit code 0 (Proceed/Await), 1 (Rollback/Drift), or 2 (Halt).                                    // | || [C.1] DOC_EX3   ||
//   Invariants: 100% testable in-process with zero os.Exit calls inside ExecuteCmd.                                 // | || [C.1] DOC_EX4   ||
//   DAR: [E-LANG-0302] -> exit 1; [E-LANG-0304] -> exit 2.                                                          // | || [C.1] DOC_EX5   ||
func ExecuteCmd(args []string, out, errOut io.Writer) int {                                                          // | || [C.1] FN_EX     ||
    if out == nil {                                                                                                  // | || [C.1] EX_ONIL   ||
        out = io.Discard                                                                                             // | || [C.1] EX_ODSC   ||
    }                                                                                                                // | || [C.1] EX_OFI    ||
    if errOut == nil {                                                                                               // | || [C.1] EX_ENIL   ||
        errOut = io.Discard                                                                                          // | || [C.1] EX_EDSC   ||
    }                                                                                                                // | || [C.1] EX_EFI    ||
    cfg, err := ParseCmdFlags(args)                                                                                  // | || [C.1] EX_PRS    ||
    if err != nil {                                                                                                  // | || [C.1] EX_PCHK   ||
        _, _ = fmt.Fprintf(errOut, "[ERR ] sync_links flag error: %v\n", err)                                        // | || [C.1] EX_PPR    ||
        return CmdExitRollback                                                                                       // | || [C.1] EX_PERR   ||
    }                                                                                                                // | || [C.1] EX_PEND   ||
    card := BuildCmdFlightCard(cfg)                                                                                  // | || [C.1] EX_CARD   ||
    if !CanCommitCmd(card) {                                                                                         // | || [C.1] EX_GCHK   ||
        return card.ExitCode                                                                                         // | || [C.1] EX_GERR   ||
    }                                                                                                                // | || [C.1] EX_GEND   ||
    return RunCmdProtocol(card.Flags, out, errOut)                                                                   // | || [C.1] EX_RUN    ||
}                                                                                                                    // | || [C.1] FN_EXE    ||
// IsCmdReady returns true when BuildCmdProofSheet earns a non-zero baton (1x).                                      // | || [C.1] DOC_RDY1  ||
//   Parameters: none (probes CLI proof sheet once).                                                                 // | || [C.1] DOC_RDY2  ||
//   Returns: true when EarnedBaton != 0, else false.                                                                // | || [C.1] DOC_RDY3  ||
//   Invariants: Non-panicking, read-only O(1) readiness probe.                                                      // | || [C.1] DOC_RDY4  ||
//   DAR: Returns false on [E-LANG-0304 | Tryte5 243/0xF3 Halt] preflight failure.                                   // | || [C.1] DOC_RDY5  ||
func IsCmdReady() bool {                                                                                             // | || [C.1] FN_RDY    ||
    return BuildCmdProofSheet().EarnedBaton != 0                                                                     // | || [C.1] RDY_RET   ||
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
    return "UNAVAILABLE"                                                                                             // | || [C.1] STS_BAD   ||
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
// || | DOC: WHY  - Operators, CI workflows, and Make targets depend on deterministic `0`/`1`/`2` exit codes.           | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Non-`+1:PROCEED` exits reverse-walk `Closing <-- Audit <-- Body` to isolate the exact fault.        | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Double-Rail Walk ([MIN/REQ]) ]---------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits & Reverse-Walk Rails ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Exit 0: valid flags, PreflightCmd green & atlas sync/check/self-test passes )       | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Exit 0: read-only `--check` / `--self-test` probe held calmly with zero writes )    | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Exit 1: unknown flag, git error, or `.links/` parity drift caught cleanly )         | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Exit 2: broken static caliper or failed PreflightCmd locks binary fail-closed )     | || [C.2] POS_4     ||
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
// || | DOC: WHY  - Identifies the `sync_links` CLI binary cleanly in logs, CI runs, and `omnicheck` audits.            | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of commit lock.            | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Conductor Identity Constant & Earned Baton ([MIN/REQ]) ]------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Conductor ID & Baton ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
// CmdModuleID publishes the dot-separated CLI conductor identity matching Block 1 @id.                              // | || [C.3] DOC_ID    ||
const CmdModuleID string = "omnicode.track7.infra.links.cmd.sync_links"                                              // | || [C.3] SEAL_ID   ||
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
// ||   : For Everyday Builders: Runs read-only drift checks or isolated self-tests cleanly with clear exit codes.      : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Keeps `func main()` as a one-line `ExecuteCmd` delegate so flag parsing,         : || [C.5] INTERMED  ||
// ||   :   self-tests, Flight Cards, and exit codes stay 100% testable under `go test -race`.                          : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-external-dep Go 1.26 `cmd_main` closing port publishing            : || [C.5] ENGINE    ||
// ||   :   `CmdModuleID`, `CmdSealed`, `CmdFlightCard`, POSIX exit map & derived ALGO-02 V2 3rd key cleanly.           : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Exit 0; calipers, preflight & triad clear and sync/check passes cleanly.   : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Exit 0; --check / --self-test holds calmly at rest with zero writes.       : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Exit 1; bad flag, git error, or `.links/` drift returns safely.            : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Exit 2; failed PreflightCmd locks binary fail-closed for inspection.       : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Genesis 28:20 (open:WEB) [C3.64[-+0-0]]                                                  : || [C.5] 3RD_KEY   ||
// ||   :   "Jacob vowed a vow, saying, 'If God will be with me, and will keep me in this way...'"                      : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
