// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Go CLI Conductor Intake & Types   | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Main/Doc | O.2 Stdlib | O.3 Exit Pins | O.4 CLI PODs | O.5 Model | O.6 Gate     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Go CLI Conductor Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]----------+ || [REQ] O.0 INDEX ||
// || | - [class]  go_opening.cmd : Zero-dep Go 1.26 CLI conductor binary (`cmd/<tool>/main.go`).                       | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Main Package & Doc : Package doc comment + `package main` inside Block 2 (zero orphans).   | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Stdlib Firewall    : Strictly Go stdlib (`errors`, `flag`, `fmt`, `io`, `os`); zero CGO.   | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] CLI & Exit Pins    : Rev 5, deterministic POSIX exit codes (`0`/`1`/`2`) & flag bounds.    | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     CLI Card & Proof   : `CmdStatus`, `CmdFlags`, `CmdFlightCard` & 16B `CmdProofSheet` POD.   | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate: Everyday/Intermediate/Systems model + verified `@intake_posture`.     | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Main Package Declaration & GoDoc | Z=0 THRESHOLD ]-----------------------------------------------------+ || [O.1] PKG_DOC   ||
// || | DOC: WHAT - Declares `package main` with CLI GoDoc cleanly inside Block 2 (zero active preamble before Block 2).| || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps CLI entrypoints (`cmd/*/main.go`) cleanly separated from Block 1 metadata & Block 5 `main()`. | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses 4-space Option A framing (`0` hard tabs) and pure `//` GoDoc comments before right rails.      | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Executable Package Header ([MIN/REQ]) ]------------------------------------------------------------ | || [O.1.1] MAIN_PKG||
// || | - - [ Group O.1.1.a: Main Package GoDoc & Identifier ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
// Command omnicmd demonstrates a zero-external-dep Go 1.26 Option A v0.2.0 CLI conductor                            // | || [O.1] DOC_1     ||
// with testable flag.NewFlagSet parsing, preflight gating & deterministic POSIX exit codes.                         // | || [O.1] DOC_2     ||
package main                                                                                                         // | || [O.1] PKG_MAIN  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-CGO & Zero-External-Dep CLI Import Firewall | Z=0 FIREWALL ]--------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Imports strictly Go stdlib CLI primitives (`errors`, `flag`, `fmt`, `io`, `os`).                    | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates third-party CLI frameworks (cobra/urfave) so binaries compile fast and offline forever.  | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - `io.Writer` injection keeps all CLI output deterministic and testable without grabbing `os.Stdout`. | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Library CLI Imports ([MIN/REQ]) ]--------------------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Stdlib-Only CLI Import List ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
import (                                                                                                             // | || [O.2] IMP_OPEN  ||
    "errors"                                                                                                         // | || [O.2] IMP_ERR   ||
    "flag"                                                                                                           // | || [O.2] IMP_FLAG  ||
    "fmt"                                                                                                            // | || [O.2] IMP_FMT   ||
    "io"                                                                                                             // | || [O.2] IMP_IO    ||
    "os"                                                                                                             // | || [O.2] IMP_OS    ||
)                                                                                                                    // | || [O.2] IMP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable CLI Revision, Exit Codes & Bound Pins | Z=0 PINS ]-------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, POSIX exit codes (`0`/`0`/`1`/`2`) mapped 1:1 to T4 verdicts, and numeric flag bounds. | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Makes shell scripts, `Makefile` targets & CI gates read CLI exit status without fragile string grep.| || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Verified statically by `VerifyCmdCalipers()` inside Block 4 before any CLI command runs.            | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ABI Revision, Exit Codes & Flag Limits ([MIN/REQ]) ]----------------------------------------------- | || [O.3.1] CONSTS  ||
// || | - - [ Group O.3.1.a: CLI Exit Map & Limit Pins ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
// CmdInterfaceRev locks the canonical OmniCode CLI ABI revision (Rev 5).                                            // | || [O.3] DOC_REV   ||
const CmdInterfaceRev uint32 = 5                                                                                   // ==| || [PIN] REV=5     ||
// CmdExitProceed is the POSIX exit code for +1:PROCEED (0).                                                         // | || [O.3] DOC_EP    ||
const CmdExitProceed int = 0                                                                                       // ==| || [EXIT] PROCEED  ||
// CmdExitAwait is the POSIX exit code for clean 0:AWAIT / dry-run rest (0).                                         // | || [O.3] DOC_EA    ||
const CmdExitAwait int = 0                                                                                           // | || [EXIT] AWAIT    ||
// CmdExitRollback is the POSIX exit code for -1:ROLLBACK argument/validation failure (1).                           // | || [O.3] DOC_ER    ||
const CmdExitRollback int = 1                                                                                        // | || [EXIT] ROLLBACK ||
// CmdExitHalt is the POSIX exit code for NULL:HALT internal preflight tripwire (2).                                 // | || [O.3] DOC_EH    ||
const CmdExitHalt int = 2                                                                                            // | || [EXIT] HALT     ||
// CmdMinLimit is the minimum bounded worker/batch flag value (1).                                                   // | || [O.3] DOC_MIN   ||
const CmdMinLimit uint32 = 1                                                                                         // | || [PIN] MIN=1     ||
// CmdDefaultLimit is the default balanced workstation limit (8).                                                    // | || [O.3] DOC_DEF   ||
const CmdDefaultLimit uint32 = 8                                                                                     // | || [DFLT] DEF=8    ||
// CmdMaxLimit is the inclusive upper bound preventing runaway CLI concurrency (64).                                 // | || [O.3] DOC_MAX   ||
const CmdMaxLimit uint32 = 64                                                                                      // ==| || [PIN] MAX=64    ||
// CmdErrOk marks a clean zero-error Track 7 CLI diagnostic code (0).                                                // | || [O.3] DOC_E0    ||
const CmdErrOk uint16 = 0                                                                                            // | || [ERR] OK=0      ||
// CmdErrFault marks a recoverable CLI flag or limit fault [E-T7-0001] (1).                                          // | || [O.3] DOC_E1    ||
const CmdErrFault uint16 = 1                                                                                         // | || [ERR] FAULT=1   ||
// CmdErrTripwire marks a fail-closed CLI preflight tripwire halt [E-T7-0002] (2).                                   // | || [O.3] DOC_E2    ||
const CmdErrTripwire uint16 = 2                                                                                    // ==| || [ERR] TRIP=2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: CLI Quad-State Status, Flag Record & Flight Card | Z=0 ONTOLOGY ]--------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `CmdStatus`, `CmdFlags`, `CmdFlightCard` value structs & `ErrCmdFault` sentinel.            | || [O.4] DOC_WHAT  ||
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
    // DryRun holds true when caller requests read-only status/preview without writes.                               // | || [O.4] FLG_F1    ||
    DryRun bool                                                                                                      // | || [POD] DRY_RUN   ||
    // Verbose enables extra diagnostic lines on the supplied io.Writer.                                             // | || [O.4] FLG_F2    ||
    Verbose bool                                                                                                     // | || [POD] VERBOSE   ||
    // Limit bounds batch or worker size inside [CmdMinLimit ..= CmdMaxLimit].                                       // | || [O.4] FLG_F3    ||
    Limit uint32                                                                                                     // | || [POD] LIMIT     ||
}                                                                                                                    // | || [POD] END_FLG   ||
// CmdFlightCard captures Block 5 CLI execution telemetry & POSIX exit mapping.                                      // | || [O.4] DOC_FC    ||
// Populated once (1x) in Block 5 C.1 from Block 4 A.5 BuildCmdProofSheet and verified by                            // | || [O.4] DOC_FC2   ||
// Block 5 C.4 CanCommitCmd before committing any CLI exit outcome.                                                  // | || [O.4] DOC_FC3   ||
type CmdFlightCard struct {                                                                                          // | || [O.4] FC_DEF    ||
    // Flags holds the normalized CLI flags applied during execution.                                                // | || [O.4] FC_F1     ||
    Flags CmdFlags                                                                                                   // | || [POD] FLAGS     ||
    // ExitCode holds the deterministic POSIX exit status (0, 1, or 2).                                              // | || [O.4] FC_F2     ||
    ExitCode int                                                                                                     // | || [POD] EXIT      ||
    // MacroCPI tracks outer ground clarity (+1, 0, -1, -2).                                                         // | || [O.4] FC_F3     ||
    MacroCPI int8                                                                                                    // | || [POD] MACRO     ||
    // MicroSI tracks inner CLI verdict (+1, 0, -1, -2).                                                             // | || [O.4] FC_F4     ||
    MicroSI int8                                                                                                     // | || [POD] MICRO     ||
}                                                                                                                  // ==| || [POD] END_FC    ||
// CmdProofSheet is a 16-byte value POD sealing Block 4 CLI criteria & earned ladder baton.                          // | || [O.4] DOC_PS1   ||
// Synthesized once (1x) by BuildCmdProofSheet in Block 4 A.5; EarnedBaton is non-zero                               // | || [O.4] DOC_PS2   ||
// strictly when Validity > 0 and T4Verdict >= CmdAwait (0).                                                         // | || [O.4] DOC_PS3   ||
type CmdProofSheet struct {                                                                                          // | || [O.4] PS_DEF    ||
    // EarnedBaton is non-zero strictly when Validity > 0 and T4Verdict >= 0 (bytes 0..3).                           // | || [O.4] PS_F1     ||
    EarnedBaton uint32                                                                                               // | || [POD] PS_BATON  ||
    // CriteriaMask holds the 4-bit section pass bitmask (0x000F clean; bytes 4..5).                                 // | || [O.4] PS_F2     ||
    CriteriaMask uint16                                                                                              // | || [POD] PS_MASK   ||
    // EscalationCode maps faults to CmdErrOk/Fault/Tripwire [E-T7-0001..0002] (6..7).                               // | || [O.4] PS_F3     ||
    EscalationCode uint16                                                                                            // | || [POD] PS_ESC    ||
    // Sec1Verify records Section 1 Always-Pass CLI caliper verdict (+1/-1/-2; byte 8).                              // | || [O.4] PS_F4     ||
    Sec1Verify int8                                                                                                  // | || [POD] PS_SEC1   ||
    // Sec2Validate records Section 2 Never-Fail preflight verdict (+1/-1; byte 9).                                  // | || [O.4] PS_F5     ||
    Sec2Validate int8                                                                                                // | || [POD] PS_SEC2   ||
    // Sec3Triad records Section 3 Triad-Gate live verdict (+1/0/-1/-2; byte 10).                                    // | || [O.4] PS_F6     ||
    Sec3Triad int8                                                                                                   // | || [POD] PS_SEC3   ||
    // Sec4Emerge records Section 4 Emergence readiness verdict (+1/-1; byte 11).                                    // | || [O.4] PS_F7     ||
    Sec4Emerge int8                                                                                                  // | || [POD] PS_SEC4   ||
    // Validity records structural validity (+1 valid, -1 invalid, -2 halt; byte 12).                                // | || [O.4] PS_F8     ||
    Validity int8                                                                                                    // | || [POD] PS_VALID  ||
    // Soundness records runtime soundness (+1 full, 0 await, -1 fault; byte 13).                                    // | || [O.4] PS_F9     ||
    Soundness int8                                                                                                   // | || [POD] PS_SOUND  ||
    // T4Verdict holds the monotone meet across all four sections (+1/0/-1/-2; byte 14).                             // | || [O.4] PS_F10    ||
    T4Verdict int8                                                                                                   // | || [POD] PS_T4     ||
    // Reserved stays 0 to preserve explicit 16-byte alignment symmetry (byte 15).                                   // | || [O.4] PS_F11    ||
    Reserved uint8                                                                                                   // | || [POD] PS_PAD    ||
}                                                                                                                  // ==| || [POD] END_PS    ||
// ErrCmdFault marks a CLI flag parse or validation error without panicking.                                         // | || [O.4] DOC_ERR   ||
var ErrCmdFault = errors.New("cli validation failed")                                                                // | || [O.4] ERR_VAR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Sets clear command options, safe limits & exit codes before the tool touches work.     : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Isolates `package main`, stdlib imports, exit constants, and value-typed flags   : || [O.5] INTERMED  ||
// ||   :   inside Block 2 so Block 3 parses flags cleanly without mutating global `os.Args` or `flag.CommandLine`.     : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-external-dep Go 1.26 CLI conductor intake (`CGO_ENABLED=0`,        : || [O.5] ENGINE    ||
// ||   :   `io.Writer` testable) ready for `cmd/<tool>/main.go` across Track 4 FaithNet & Track 7 `infra/omni`.        : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=go_opening.cmd | wx_safe=true | zero_deps=true | cgo=false | python=false               : || [O.6] POSTURE   ||
// ||   : @intake_posture+ egress=false | read_only=true | no_leak=true | audience=tri                                  : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ schema_tier=template_schema | subsections=4 | groups=4                                       : || [O.6] POSTURE++ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+
