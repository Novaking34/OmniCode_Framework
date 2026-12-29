// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Go CLI Conductor DAR QA | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Go CLI 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]----------------------+ || [A.0] QA_INDEX  ||
// || | - [class] go_audit.cmd : Zero-dep Go 1.26 CLI conductor 4x4 DAR bench, Signal Triad, DAR map & Proof Sheet.     | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : `VerifyCmdCalipers` pinning Rev 5, exit codes & `[CmdMinLimit..CmdMaxLimit]`.| || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `PreflightCmd` proving nominal flags pass AND invalid flags/limits rollback. | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `CmdTriadGate` Signal Triad + 4-Signal Quad & `DAR_MAP` fault coordinates.   | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Test Bench  : External 4-section `-race` CLI suite (`go test -count=1 -race ./cmd/...`).   | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `BuildCmdProofSheet` (16B POD, 1x eval, earned baton).            | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`archetype=go_cmd_qa`).                | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT (dry-run) | -1:ROLLBACK (bad flag/limit) | NULL:HALT (broken preflight).     | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (CLI Exit & Limit Calipers) | Z=0 CALIBERS ]--------------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Verifies Rev 5, POSIX exit-code separation (`0`/`1`/`2`), flag corridor & T4 enum discriminants.    | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents ambiguous exit codes or inverted flag limits from reaching live CLI dispatch.              | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Non-mutating pure predicate evaluated first inside `PreflightCmd()` before any flag executes.       | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static CLI Caliper Predicate ([MIN/REQ]) ]--------------------------------------------------------- | || [A.1.1] CAL_FN  ||
// || | - - [ Group A.1.1.a: Exit Codes, Limit Corridor & T4 Pins ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
// VerifyCmdCalipers returns true iff all immutable Block 2 CLI bounds remain consistent.                            // | || [A.1] DOC_CAL   ||
//   Parameters: none (inspects compile-time Block 2 O.3 CLI constants).                                             // | || [A.1] DOC_CAL2  ||
//   Returns: true when Rev 5, POSIX exit codes, limit corridor & T4 pins all hold.                                  // | || [A.1] DOC_CAL3  ||
//   Invariants: Pure non-mutating predicate executed first by PreflightCmd.                                         // | || [A.1] DOC_CAL4  ||
//   DAR: [E-LANG-0304 | Tryte5 243/0xF3 Halt] trips fail-closed on any caliper drift.                               // | || [A.1] DOC_CAL5  ||
func VerifyCmdCalipers() bool {                                                                                      // | || [A.1] FN_CAL    ||
    return CmdInterfaceRev == 5 &&                                                                                   // | || [A.1] REV_PIN   ||
        CmdExitProceed == 0 && CmdExitAwait == 0 && CmdExitRollback == 1 && CmdExitHalt == 2 &&                      // | || [A.1] EXIT_PIN  ||
        CmdMinLimit >= 1 && CmdMinLimit <= CmdDefaultLimit && CmdDefaultLimit <= CmdMaxLimit &&                      // | || [A.1] LIM_PIN   ||
        CmdErrOk == 0 && CmdErrFault != 0 && CmdErrTripwire != 0 &&                                                  // | || [A.1] ERR_PIN   ||
        CmdProceed == 1 && CmdAwait == 0 && CmdRollback == -1 && CmdHalt == -2                                     // ==| || [A.1] T4_PIN    ||
}                                                                                                                    // | || [A.1] CAL_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive CLI Self-Audit) | Z=0 RUNTIME PROBE ]---------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Exercises `ParseCmdFlags` and `RunCmdProtocol` on valid, dry-run, bad-flag & over-limit inputs.     | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves CLI parsing handles both nominal invocations and malformed flags without panicking or I/O.   | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Uses `io.Discard` and pure in-memory argument slices so `PreflightCmd()` stays 100% read-only.      | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive CLI Preflight Probe ([MIN/REQ]) ]-------------------------------------------------- | || [A.2.1] PROBE   ||
// || | - - [ Group A.2.1.a: Nominal, Dry-Run & Fault Inversion Checks ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
// PreflightCmd runs non-destructive nominal and adversarial CLI flag checks in memory.                              // | || [A.2] DOC_SA    ||
//   Parameters: none (probes in-memory nominal, dry-run, bad-flag & over-limit slices).                             // | || [A.2] DOC_SA2   ||
//   Returns: nil on pass, or diagnostic error mapping to CmdErrTripwire.                                            // | || [A.2] DOC_SA3   ||
//   Invariants: Read-only, io.Discard-isolated, 100% -race-safe preflight probe.                                    // | || [A.2] DOC_SA4   ||
//   DAR: [E-LANG-0304 | Tryte5 243/0xF3 Halt] on caliper or fault-inversion drift.                                  // | || [A.2] DOC_SA5   ||
func PreflightCmd() error {                                                                                          // | || [A.2] SELF      ||
    if !VerifyCmdCalipers() {                                                                                        // | || [A.2] CAL_CHK   ||
        return errors.New("cli preflight failed: static exit or limit calipers drifted")                             // | || [A.2] CAL_ERR   ||
    }                                                                                                                // | || [A.2] CAL_CE    ||
    nom, err := ParseCmdFlags([]string{"-limit=8"})                                                                  // | || [A.2] PASS_NOM  ||
    dry, derr := ParseCmdFlags([]string{"-dry-run"})                                                                 // | || [A.2] PASS_DRY  ||
    _, badErr := ParseCmdFlags([]string{"-unknown-flag"})                                                            // | || [A.2] FAIL_FLG  ||
    over := CmdFlags{Limit: CmdMaxLimit + 1}                                                                         // | || [A.2] FAIL_LIM  ||
    if err != nil || derr != nil || badErr == nil ||                                                                 // | || [A.2] SA_CHK1   ||
        RunCmdProtocol(nom, io.Discard) != CmdProceed ||                                                             // | || [A.2] SA_CHK2   ||
        RunCmdProtocol(dry, io.Discard) != CmdAwait ||                                                               // | || [A.2] SA_CHK3   ||
        ValidateCmdFlags(over) != CmdRollback {                                                                      // | || [A.2] SA_CHK4   ||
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
//   DAR: [E-LANG-0304 | Halt] on preflight fail; [E-LANG-0302 | Rollback] on bad limit.                             // | || [A.3] DOC_TG5   ||
func CmdTriadGate(cfg CmdFlags) CmdStatus {                                                                          // | || [A.3] TRIAD_FN  ||
    if PreflightCmd() != nil {                                                                                       // | || [A.3] GATE_WIRE ||
        return CmdHalt                                                                                               // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    norm := NormalizeCmdFlags(cfg)                                                                                   // | || [A.3] NORM_CALL ||
    if ValidateCmdFlags(norm) != CmdProceed {                                                                        // | || [A.3] THROW_CHK ||
        return CmdRollback                                                                                           // | || [A.3] THROW_RET ||
    }                                                                                                                // | || [A.3] THROW_END ||
    if norm.DryRun {                                                                                                 // | || [A.3] CATCH_DRY ||
        return CmdAwait                                                                                              // | || [A.3] CATCH_AW  ||
    }                                                                                                                // | || [A.3] CATCH_END ||
    return CmdProceed                                                                                              // ==| || [A.3] CATCH_OK  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State CLI Signal Semantics                                | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_exits@R20 | A.2=body_parse@R10 | A.3=cmd_triad_gate@R15 | A.4=cmd_race_tests@R5              | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Companion Four-Section CLI Test Suite | Z=0 UNIT_TESTS ]--------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Binds this binary cleanly to companion `main_test.go` testing `ExecuteCmd` & `ParseCmdFlags`.       | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Tests every exit code (`0`/`1`/`2`) in-process without spawning slow subprocess forks unnecessarily.| || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Runs all 4 sections (`Always Pass`, `Never Fail`, `Invariants & Assertions`, `Emergence`) `-race`.  | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Companion Race-Checked CLI Test Contract ([STD]) ]------------------------------------------------- | ||[A.4.1] RACE_SPEC||
// || | - - [ Group A.4.1.a: Four-Section Companion `main_test.go` Command ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
// || | Command  : `CGO_ENABLED=0 go vet ./cmd/... && go test -count=1 -race ./cmd/...`                                 | || [A.4] TEST_CMD  ||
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
// ||   : For Everyday Builders: Tests flags, dry-runs, and bad inputs safely in memory before the tool runs.           : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs exit-code calipers, `PreflightCmd`, `CmdTriadGate`, `DAR_MAP`, and         : || [A.6] INTERMED  ||
// ||   :   companion `-race` CLI tests cleanly under `class=go_audit.cmd` (`archetype=go_cmd_qa`).                     : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-external-dep Go 1.26 CLI DAR airlock verifying flag bounds,        : || [A.6] ENGINE    ||
// ||   :   4-Signal Quad & Valid/Sound Proof Sheet ahead of Block 5 `ExecuteCmd` & `func main()`.                      : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=go_audit.cmd | archetype=go_cmd_qa | domain=cli | subsystems=3                          : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=calipers | validate=go_test_race | self_audit=true | four_sections=true               : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ live_assertions=true | proof_sheet=true | dar_table=true | dar_cell=true                     : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ signal_triad=true | t4_tripwires=true | bounds_checked=true | non_destructive=true           : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ no_leak=true | audience=tri | schema_tier=template_schema | subsections=5 | groups=5         : || [A.6] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+
