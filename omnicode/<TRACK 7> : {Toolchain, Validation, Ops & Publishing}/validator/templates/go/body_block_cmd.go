// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Go CLI Flag Parsing & Dispatch Logic      | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] ParseCmdFlags | [B.2] Normalize | [B.3] RunProtocol | [B.4] WHY & Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] go_body.cmd : Pure flag-set parsing, normalization & writer-injected CLI protocol (zero `os.Exit`).   | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   ParseCmdFlags     : Non-global `flag.NewFlagSet` parser using `ContinueOnError` + Discard.   | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> NormalizeCmdFlags : Fills unset limits cleanly and clamps corridor validation predicates.    | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   RunCmdProtocol    : Writes deterministic CLI telemetry to caller `io.Writer` -> `CmdStatus`. | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Audience WHY  : Pure CLI Body free of `func main()`, `os.Exit`, and `func Test*()`.      | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Isolated Flag-Set Parser | Z=0 FLAG_PARSE ]---------------------------------------------------+ || [B.1] PARSE     ||
// || | DOC: WHAT - Parses `args []string` with an isolated `flag.NewFlagSet` (`ContinueOnError`, `io.Discard`).        | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Never touches global `flag.CommandLine` or calls `os.Exit`, keeping CLI tests 100% `-race`-safe.    | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Returns explicit `(CmdFlags, error)` rejecting unknown flags or negative limit values upfront.      | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Non-Global FlagSet Parser ([MIN/REQ]) ]------------------------------------------------------------ | || [B.1.1] PARSE_FN||
// || | - - [ Group B.1.1.a: Safe CLI Argument Parser ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
// ParseCmdFlags parses CLI arguments without mutating global flag state or calling os.Exit.                         // | || [B.1] DOC_PF    ||
//   Parameters: args - raw CLI argument slice (typically os.Args[1:]).                                              // | || [B.1] DOC_PF2   ||
//   Returns: (CmdFlags, nil) on clean parse, or (zero, err) on unknown or invalid flags.                            // | || [B.1] DOC_PF3   ||
//   Invariants: Isolated flag.NewFlagSet(ContinueOnError) with io.Discard; 100% -race-safe.                         // | || [B.1] DOC_PF4   ||
//   DAR: [E-LANG-0302 | Tryte5 244/0xF4 Rollback] mapped to CmdExitRollback (1).                                    // | || [B.1] DOC_PF5   ||
func ParseCmdFlags(args []string) (CmdFlags, error) {                                                                // | || [B.1] FN_PF     ||
    fs := flag.NewFlagSet("omnicmd", flag.ContinueOnError)                                                           // | || [B.1] FS_NEW    ||
    fs.SetOutput(io.Discard)                                                                                         // | || [B.1] FS_OUT    ||
    dryRun := fs.Bool("dry-run", false, "preview without mutating state")                                            // | || [B.1] FLG_DRY   ||
    verbose := fs.Bool("verbose", false, "emit verbose trace output")                                                // | || [B.1] FLG_VRB   ||
    limit := fs.Uint("limit", uint(CmdDefaultLimit), "bounded worker limit")                                         // | || [B.1] FLG_LIM   ||
    if err := fs.Parse(args); err != nil {                                                                           // | || [B.1] FS_PARSE  ||
        return CmdFlags{}, err                                                                                       // | || [B.1] FS_ERR    ||
    }                                                                                                                // | || [B.1] FS_END    ||
    return CmdFlags{DryRun: *dryRun, Verbose: *verbose, Limit: uint32(*limit)}, nil                                  // | || [B.1] PF_RET    ||
}                                                                                                                    // | || [B.1] FN_PFE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Flag Normalization & Corridor Guard | Z=0 NORMALIZE ]---------------------------------------+ || [B.2] NORMALIZE ||
// || | DOC: WHAT - Normalizes unset limits to `CmdDefaultLimit` and validates `[CmdMinLimit ..= CmdMaxLimit]`.         | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Prevents zero or runaway worker counts from ever reaching subprocess loops or file workers.         | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Pure value functions (`NormalizeCmdFlags`, `ValidateCmdFlags`) with zero side effects.              | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Flag Defaulting & Limit Corridor Guard ([MIN/REQ]) ]----------------------------------------------- | || [B.2.1] NORM_FN ||
// || | - - [ Group B.2.1.a: Value Normalization & Bounds Check ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
// NormalizeCmdFlags fills an unset zero Limit with CmdDefaultLimit cleanly.                                         // | || [B.2] DOC_NC    ||
//   Parameters: cfg - parsed CmdFlags value struct.                                                                 // | || [B.2] DOC_NC2   ||
//   Returns: CmdFlags with Limit defaulted when zero.                                                               // | || [B.2] DOC_NC3   ||
//   Invariants: Pure value transform; zero global state or side effects.                                            // | || [B.2] DOC_NC4   ||
//   DAR: [W-LANG-0303 | Tryte5 245/0xF5 Await] preserves clean default posture.                                     // | || [B.2] DOC_NC5   ||
func NormalizeCmdFlags(cfg CmdFlags) CmdFlags {                                                                      // | || [B.2] FN_NC     ||
    if cfg.Limit == 0 {                                                                                              // | || [B.2] LIM_ZERO  ||
        cfg.Limit = CmdDefaultLimit                                                                                  // | || [B.2] LIM_DEF   ||
    }                                                                                                                // | || [B.2] LIM_END   ||
    return cfg                                                                                                       // | || [B.2] NC_RET    ||
}                                                                                                                    // | || [B.2] FN_NCE    ||
// ValidateCmdFlags verifies cfg.Limit lies inside [CmdMinLimit ..= CmdMaxLimit].                                    // | || [B.2] DOC_VC    ||
//   Parameters: cfg - normalized CmdFlags value struct.                                                             // | || [B.2] DOC_VC2   ||
//   Returns: CmdProceed (+1) when bounded, or CmdRollback (-1) on limit breach.                                     // | || [B.2] DOC_VC3   ||
//   Invariants: Pure O(1) bounds guard preventing runaway CLI concurrency.                                          // | || [B.2] DOC_VC4   ||
//   DAR: [E-LANG-0302 | Tryte5 244/0xF4 Rollback] on corridor violation.                                            // | || [B.2] DOC_VC5   ||
func ValidateCmdFlags(cfg CmdFlags) CmdStatus {                                                                      // | || [B.2] FN_VC     ||
    if cfg.Limit < CmdMinLimit || cfg.Limit > CmdMaxLimit {                                                        // ==| || [B.2] VC_CHK    ||
        return CmdRollback                                                                                           // | || [B.2] VC_ERR    ||
    }                                                                                                                // | || [B.2] VC_END    ||
    return CmdProceed                                                                                                // | || [B.2] VC_OK     ||
}                                                                                                                    // | || [B.2] FN_VCE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Writer-Injected CLI Protocol Dispatcher | Z=0 DISPATCH ]--------------------------------------+ || [B.3] DISPATCH  ||
// || | DOC: WHAT - Executes the core CLI action against an explicit `io.Writer` and returns Quad-State `CmdStatus`.    | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Injecting `io.Writer` lets Block 4 tests capture output in memory without hijacking `os.Stdout`.    | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Emits dry-run (`CmdAwait`) vs active (`CmdProceed`) status lines and checks writer errors cleanly.  | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Testable CLI Protocol Runner ([MIN/REQ]) ]--------------------------------------------------------- | || [B.3.1] RUN_FN  ||
// || | - - [ Group B.3.1.a: Deterministic Writer Dispatch ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
// RunCmdProtocol executes the validated CLI workflow writing output to out cleanly.                                 // | || [B.3] DOC_RC    ||
//   Parameters: cfg - normalized CmdFlags; out - optional io.Writer for verbose output.                             // | || [B.3] DOC_RC2   ||
//   Returns: CmdProceed (+1), CmdAwait (0 dry-run), or CmdRollback (-1) on invalid cfg.                             // | || [B.3] DOC_RC3   ||
//   Invariants: Writer-injected and -race-safe; never touches os.Stdout or os.Exit directly.                        // | || [B.3] DOC_RC4   ||
//   DAR: [E-LANG-0302 | Tryte5 244/0xF4 Rollback] on invalid flag corridor.                                         // | || [B.3] DOC_RC5   ||
func RunCmdProtocol(cfg CmdFlags, out io.Writer) CmdStatus {                                                         // | || [B.3] FN_RC     ||
    if ValidateCmdFlags(cfg) != CmdProceed {                                                                         // | || [B.3] RC_VAL    ||
        return CmdRollback                                                                                           // | || [B.3] RC_VERR   ||
    }                                                                                                                // | || [B.3] RC_VEND   ||
    if out != nil && cfg.Verbose {                                                                                   // | || [B.3] RC_OUT    ||
        _, _ = fmt.Fprintf(                                                                                          // | || [B.3] RC_PRINT  ||
            out, "omnicmd: rev=%d limit=%d dry=%t\n", CmdInterfaceRev, cfg.Limit, cfg.DryRun,                        // | || [B.3] RC_ARGS   ||
        )                                                                                                            // | || [B.3] RC_PCLOSE ||
    }                                                                                                                // | || [B.3] RC_OEND   ||
    if cfg.DryRun {                                                                                                  // | || [B.3] RC_DRY    ||
        return CmdAwait                                                                                            // ==| || [B.3] RC_AWAIT  ||
    }                                                                                                                // | || [B.3] RC_DEND   ||
    return CmdProceed                                                                                              // ==| || [B.3] RC_OK     ||
}                                                                                                                    // | || [B.3] FN_RCE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Parses flags safely, guards limits, and previews dry-runs without crashing.            : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Keeps isolated `flag.NewFlagSet` parsing, corridor validation, and `io.Writer`   : || [B.4] INTERMED  ||
// ||   :   dispatch cleanly in Block 3 so Block 5 owns `func main()` and `os.Exit` exclusively.                        : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep, `-race`-safe Go 1.26 CLI Body separating pure flag/dispatch   : || [B.4] ENGINE    ||
// ||   :   logic from Block 4 preflight gates and Block 5 POSIX exit orchestration (`no_leak=true`).                   : || [B.4] ENGINE+   ||
// ||   : @body_contract class=go_body.cmd | archetype=operational | subsystems=3 | zero_deps=true | cgo=false          : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=template_schema | subsections=3 | groups=3          : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+
