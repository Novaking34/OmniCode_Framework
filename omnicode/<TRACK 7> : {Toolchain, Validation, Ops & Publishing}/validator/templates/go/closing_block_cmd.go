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
// || | DOC: WHAT - Runs Block 4 `CmdTriadGate` first, builds `CmdFlightCard`, runs `ExecuteCmd`, and hosts `main()`.   | || [C.1] DOC_WHAT  ||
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
    return BuildCmdProofSheet(CmdFlags{Limit: CmdDefaultLimit}).EarnedBaton != 0                                     // | || [C.1] RDY_RET   ||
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
// || | - await    : 0:AWAIT      ( Exit 0: `-dry-run` preview or read-only status probe held calmly at rest )          | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Exit 1: unknown flag, out-of-corridor limit, or rejected user argument caught )     | || [C.2] POS_3     ||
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
// || | DOC: WHY  - Identifies every Track 4/7 Go CLI binary cleanly in logs, telemetry & `omnicheck` audits.           | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of commit lock.            | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Conductor Identity Constant & Earned Baton ([MIN/REQ]) ]------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Conductor ID & Baton ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
// CmdModuleID publishes the dot-separated CLI conductor identity matching Block 1 @id.                              // | || [C.3] DOC_ID    ||
const CmdModuleID string = "omnicode.trackN.cmd.omnicmd"                                                             // | || [C.3] SEAL_ID   ||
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
// || | @closing_contract+ zero_deps=true | cgo=false | no_leak=true | audience=tri | schema_tier=template_schema       | || [C.4] CONTR_5   ||
// || | @closing_contract+ subsections=4 | groups=4                                                                     | || [C.4] CONTR_6   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Runs self-checks first, executes the command safely, and returns clear exit codes.     : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Keeps `func main()` as a one-line `ExecuteCmd` delegate so flag parsing,         : || [C.5] INTERMED  ||
// ||   :   dry-runs, Flight Cards, and exit codes stay 100% testable under `go test -race`.                            : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-external-dep Go 1.26 `cmd_main` closing port publishing            : || [C.5] ENGINE    ||
// ||   :   `CmdModuleID`, `CmdSealed`, `CmdFlightCard`, POSIX exit map & derived ALGO-02 V2 3rd key cleanly.           : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Exit 0; calipers, preflight & triad clear and protocol finishes clean.     : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Exit 0; dry-run preview holds cleanly at rest with zero state mutation.    : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Exit 1; bad flag or out-of-range limit returns safely without panic.       : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Exit 2; failed PreflightCmd locks binary fail-closed for inspection.       : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key <Book Chapter:Verse> (<open:WEB|close:KJV>) [<THIRD_COORD>]                              : || [C.5] 3RD_KEY   ||
// ||   :   "<Exact Track 3 .txt verse text of derived 3rd key witness>"                                                : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
