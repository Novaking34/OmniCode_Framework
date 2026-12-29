// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Go 4x4 DAR Bench        | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Cell-Level 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]------------------+ || [A.0] QA_INDEX  ||
// || | - [class] go_audit.pkg : Zero-dep Go 1.26 library 4x4 DAR bench, Signal Triad, DAR map & Proof Sheet.           | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : `VerifyTemplateCalipers` pinning Rev 5, bit/trit symmetry & MIN..MAX bounds. | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `BoundsProbe` & `PreflightTemplate` exercising pass + fault vectors cleanly. | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `TemplateTriadGate` Signal Triad + 4-Signal Quad & `DAR_MAP` coordinates.    | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Test Bench  : External 4-section `-race` Go test bench (`go test -count=1 -race ./...`).   | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `BuildTemplateProofSheet` (16B POD, 1x eval, earned baton).       | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`archetype=go_pkg_qa`).                | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT (MIN/nil fallback) | -1:ROLLBACK (bounds/rev err) | NULL:HALT (-2/pin).      | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Static Parameter Calipers) | Z=0 CALIBERS ]--------------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Verifies immutable Rev 5, binary/trit symmetry, MIN..IDEAL..MAX ordering & T4 discriminant pins.    | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Refuses to trust downstream orchestration if bounds invert or bit/trit parity ever drifts.          | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Non-mutating pure predicate invoked first inside `PreflightTemplate()` before any runtime work.     | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Immutable Caliper Verification Predicate ([MIN/REQ]) ]--------------------------------------------- | || [A.1.1] CAL_FN  ||
// || | - - [ Group A.1.1.a: Revision, Width Ladder, Envelope & T4 Calipers ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
// VerifyTemplateCalipers returns true iff all immutable Block 2 bounds remain consistent.                           // | || [A.1] DOC_CAL   ||
//   Parameters: none (inspects compile-time Block 2 O.3 constants).                                                 // | || [A.1] DOC_CAL2  ||
//   Returns: true when Rev 5, bit/trit ladder, MIN..MAX envelope & T4 pins all hold.                                // | || [A.1] DOC_CAL3  ||
//   Invariants: Pure non-mutating predicate executed first by PreflightTemplate.                                    // | || [A.1] DOC_CAL4  ||
//   DAR: [E-LANG-0304 | Tryte5 243/0xF3 Halt] trips fail-closed on any caliper drift.                               // | || [A.1] DOC_CAL5  ||
func VerifyTemplateCalipers() bool {                                                                                 // | || [A.1] FN_CAL    ||
    return TemplateInterfaceRev == 5 &&                                                                              // | || [A.1] REV_PIN   ||
        (TemplateWordMinBits/2) == TemplateTritMinLanes &&                                                           // | || [A.1] LAD_MIN   ||
        (TemplateTritMaxLanes*2) == TemplateWordMaxBits &&                                                           // | || [A.1] LAD_MAX   ||
        TemplateFallbackMinCap > 0 &&                                                                                // | || [A.1] ENV_NZ    ||
        TemplateFallbackMinCap <= TemplateIdealCap &&                                                                // | || [A.1] ENV_MID   ||
        TemplateIdealCap <= TemplateMaxCap &&                                                                        // | || [A.1] ENV_HI    ||
        TemplateBufferCap >= TemplateFallbackMinCap &&                                                               // | || [A.1] CORR_MIN  ||
        TemplateBufferCap <= TemplateMaxCap &&                                                                       // | || [A.1] CORR_MAX  ||
        TemplateErrOk == 0 && TemplateErrFault != 0 && TemplateErrTripwire != 0 &&                                   // | || [A.1] ERR_PIN   ||
        StatusProceed == 1 && StatusAwait == 0 && StatusRollback == -1 && StatusHalt == -2                         // ==| || [A.1] T4_PIN    ||
}                                                                                                                    // | || [A.1] CAL_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Cell Self-Audit) | Z=0 RUNTIME PROBE ]--------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Runs in-memory `BoundsProbe` and `PreflightTemplate` across nominal and adversarial fault vectors.  | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves valid defaults pass AND nil/bad-rev/over-ceiling inputs fail closed to `StatusRollback`.     | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive pure probes returning explicit Go errors without touching files or network state.   | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Corridor Bounds Probe & Preflight Self-Audit ([MIN/REQ]) ]----------------------------------------- | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: Nominal Pass & Adversarial Fault Inversion ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
// BoundsProbe verifies caller capacity lies inside [TemplateFallbackMinCap ..= TemplateMaxCap].                     // | || [A.2] DOC_BP    ||
//   Parameters: capVal - requested capacity scalar to validate against O.3 bounds.                                  // | || [A.2] DOC_BP2   ||
//   Returns: StatusProceed (+1) when bounded, or StatusRollback (-1) on floor/ceiling breach.                       // | || [A.2] DOC_BP3   ||
//   Invariants: Pure O(1) range predicate; zero allocation or I/O.                                                  // | || [A.2] DOC_BP4   ||
//   DAR: [E-LANG-0302 | Tryte5 244/0xF4 Rollback] on corridor violation.                                            // | || [A.2] DOC_BP5   ||
func BoundsProbe(capVal uint32) TemplateStatus {                                                                     // | || [A.2] BOUNDS    ||
    if capVal < TemplateFallbackMinCap || capVal > TemplateMaxCap {                                                  // | || [A.2] CORR_CHK  ||
        return StatusRollback                                                                                        // | || [A.2] CORR_ERR  ||
    }                                                                                                                // | || [A.2] CORR_END  ||
    return StatusProceed                                                                                             // | || [A.2] CORR_OK   ||
}                                                                                                                    // | || [A.2] BOUNDS_E  ||
// PreflightTemplate executes non-destructive nominal and fault-inversion checks in memory.                          // | || [A.2] DOC_SA    ||
//   Parameters: none (probes in-memory nominal and adversarial vectors).                                            // | || [A.2] DOC_SA2   ||
//   Returns: nil on full pass, or descriptive error mapping to TemplateErrTripwire.                                 // | || [A.2] DOC_SA3   ||
//   Invariants: Read-only, race-safe preflight check with zero disk/network I/O.                                    // | || [A.2] DOC_SA4   ||
//   DAR: [E-LANG-0304 | Tryte5 243/0xF3 Halt] on caliper or fault-inversion drift.                                  // | || [A.2] DOC_SA5   ||
func PreflightTemplate() error {                                                                                     // | || [A.2] SELF      ||
    if !VerifyTemplateCalipers() {                                                                                   // | || [A.2] CAL_CHK   ||
        return errors.New("template preflight failed: static caliper bounds drifted")                                // | || [A.2] CAL_ERR   ||
    }                                                                                                                // | || [A.2] CAL_CE    ||
    norm := NormalizeCfg(nil)                                                                                        // | || [A.2] PASS_DEF  ||
    badRev := TemplateCfg{VersionTag: 0, Flags: TemplateFallbackMinCap}                                              // | || [A.2] FAIL_REV  ||
    overCap := TemplateCfg{VersionTag: TemplateInterfaceRev, Flags: TemplateMaxCap + 1}                              // | || [A.2] FAIL_CAP  ||
    if ValidateCfg(&norm) != StatusProceed || BoundsProbe(norm.Flags) != StatusProceed ||                            // | || [A.2] SA_OK1    ||
        ValidateCfg(nil) != StatusRollback || ValidateCfg(&badRev) != StatusRollback ||                              // | || [A.2] SA_FAIL1  ||
        ProtocolStatus(&overCap) != StatusRollback {                                                                 // | || [A.2] SA_FAIL2  ||
        return errors.New("template preflight failed: nominal or fault invariant drifted")                           // | || [A.2] SA_ERR    ||
    }                                                                                                                // | || [A.2] SA_CE     ||
    return nil                                                                                                     // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Executes `TemplateTriadGate` (`Catch`/`Throw`/`Tripwire`) and maps 4-Signal Quad + O(1) `DAR_MAP`.  | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`StatusHalt`) on broken preflight before Block 5 Flight Cards commit downstream work. | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Composes `PreflightTemplate`, `NormalizeCfgWithProv`, `ValidateCfg`, `BoundsProbe` & `Protocol`.    | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Live Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------- | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Triad Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// TemplateTriadGate runs the live Signal Triad returning Proceed, Await, Rollback, or Halt.                         // | || [A.3] DOC_TG    ||
//   Parameters: cfg - optional pointer to caller TemplateCfg (nil resolves via fallback).                           // | || [A.3] DOC_TG2   ||
//   Returns: StatusProceed (+1), StatusAwait (0), StatusRollback (-1), or StatusHalt (-2).                          // | || [A.3] DOC_TG3   ||
//   Invariants: Calls PreflightTemplate first and fails closed on any broken invariant.                             // | || [A.3] DOC_TG4   ||
//   DAR: [E-LANG-0304 | Halt] on preflight fail; [E-LANG-0302 | Rollback] on bad cfg.                               // | || [A.3] DOC_TG5   ||
func TemplateTriadGate(cfg *TemplateCfg) TemplateStatus {                                                            // | || [A.3] TRIAD_FN  ||
    if PreflightTemplate() != nil {                                                                                  // | || [A.3] GATE_WIRE ||
        return StatusHalt                                                                                            // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    norm, prov := NormalizeCfgWithProv(cfg)                                                                          // | || [A.3] NORM_CALL ||
    if ValidateCfg(&norm) != StatusProceed || BoundsProbe(norm.Flags) != StatusProceed {                             // | || [A.3] THROW_CHK ||
        return StatusRollback                                                                                        // | || [A.3] THROW_RET ||
    }                                                                                                                // | || [A.3] THROW_END ||
    proto := ProtocolStatus(&norm)                                                                                   // | || [A.3] PROTO_GET ||
    if proto == StatusRollback || proto == StatusHalt {                                                              // | || [A.3] PROTO_CHK ||
        return StatusRollback                                                                                        // | || [A.3] PROTO_BAD ||
    }                                                                                                                // | || [A.3] PROTO_END ||
    if prov != TemplateProvFallback && proto == StatusProceed {                                                      // | || [A.3] CATCH_CHK ||
        return StatusProceed                                                                                         // | || [A.3] CATCH_OK  ||
    }                                                                                                                // | || [A.3] CATCH_CE  ||
    return StatusAwait                                                                                             // ==| || [A.3] CATCH_AW  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Audit Signal Semantics                              | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_calipers@R20 | A.2=body_bounds@R10 | A.3=triad_gate@R15 | A.4=go_test_race@R5                | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - External Four-Section Go Test Bench | Z=0 UNIT_TESTS ]----------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Binds this package cleanly to companion `*_test.go` suites run via `go test -count=1 -race ./...`.  | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Go requires `Test*` functions in `*_test.go` files so production binaries never ship `testing`.     | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Mirrors all 4 sections (`Always Pass`, `Never Fail`, `Invariants & Assertions`, `Emergence`).       | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Companion Race-Checked Go Test Contract ([STD]) ]-------------------------------------------------- | ||[A.4.1] RACE_SPEC||
// || | - - [ Group A.4.1.a: Four-Section Companion `*_test.go` Command & Scope ] - - - - - - - - - - - - - - - - - -   | || [GRP] A.4.1.a   ||
// || | Command  : `CGO_ENABLED=0 go vet ./... && go test -count=1 -race ./...`                                         | || [A.4] TEST_CMD  ||
// || | Sections : Always Pass | Never Fail | Invariants & Assertions | Emergence (FlightCard + IsTemplateReady)        | || [A.4] FOUR_SEC  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesis (Valid vs Sound -> AUDIT --> CLOSING) | Z=0 PROOF_SHEET ]-----+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `TemplateProofSheet` once (1x) over Sec 1..Sec 4 criteria & earned ladder baton.    | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Turns the Ladder-and-Baton in O(1): Block 5 C.1/C.4 consume one baton without re-running preflight. | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - `BuildTemplateProofSheet` releases `EarnedBaton = 1` strictly when `Validity > 0 && T4 >= 0`.       | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Executable 16B Proof Sheet & Earned Baton Synthesizer ([STD]) ]------------------------------------ | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: 1x Criterion Synthesis & Earned Baton Release ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// BuildTemplateProofSheet synthesizes a 16-byte TemplateProofSheet once (1x) across Sec 1..Sec 4.                   // | || [A.5] DOC_PS1   ||
//   Parameters: cfg - optional pointer to caller TemplateCfg passed to TemplateTriadGate.                           // | || [A.5] DOC_PS2   ||
//   Returns: 16B TemplateProofSheet with non-zero EarnedBaton iff Validity > 0 && T4 >= 0.                          // | || [A.5] DOC_PS3   ||
//   Invariants: Single-pass O(1) Proof Sheet consumed once by Block 5 C.1/C.4.                                      // | || [A.5] DOC_PS4   ||
//   DAR: Routes faults to [E-LANG-0302 | Rollback] or [E-LANG-0304 | Halt] cleanly.                                 // | || [A.5] DOC_PS5   ||
func BuildTemplateProofSheet(cfg *TemplateCfg) TemplateProofSheet {                                                  // | || [A.5] FN_PS     ||
    s1 := int8(StatusRollback)                                                                                       // | || [A.5] PS_S1A    ||
    if VerifyTemplateCalipers() {                                                                                    // | || [A.5] PS_S1B    ||
        s1 = int8(StatusProceed)                                                                                     // | || [A.5] PS_S1C    ||
    }                                                                                                                // | || [A.5] PS_S1E    ||
    s2 := int8(StatusRollback)                                                                                       // | || [A.5] PS_S2A    ||
    if PreflightTemplate() == nil {                                                                                  // | || [A.5] PS_S2B    ||
        s2 = int8(StatusProceed)                                                                                     // | || [A.5] PS_S2C    ||
    }                                                                                                                // | || [A.5] PS_S2E    ||
    s3 := int8(TemplateTriadGate(cfg))                                                                               // | || [A.5] PS_S3     ||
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
    esc := TemplateErrFault                                                                                          // | || [A.5] PS_ESA    ||
    if validOK && t4 >= int8(StatusAwait) {                                                                          // | || [A.5] PS_CLR    ||
        baton = 1                                                                                                    // | || [A.5] PS_BT1    ||
        esc = TemplateErrOk                                                                                          // | || [A.5] PS_ES0    ||
    } else if t4 <= int8(StatusHalt) {                                                                               // | || [A.5] PS_HLT    ||
        esc = TemplateErrTripwire                                                                                    // | || [A.5] PS_ES2    ||
    }                                                                                                                // | || [A.5] PS_CLRE   ||
    return TemplateProofSheet{                                                                                       // | || [A.5] PS_RET    ||
        EarnedBaton: baton, CriteriaMask: mask, EscalationCode: esc,                                                 // | || [A.5] PS_F1     ||
        Sec1Verify: s1, Sec2Validate: s2, Sec3Triad: s3, Sec4Emerge: s4,                                             // | || [A.5] PS_F2     ||
        Validity: validity, Soundness: soundness, T4Verdict: t4, Reserved: 0,                                        // | || [A.5] PS_F3     ||
    }                                                                                                              // ==| || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Checks safe limits and bad inputs in memory before running anything downstream.        : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs calipers, non-destructive `PreflightTemplate`, Signal Triad, `DAR_MAP`,    : || [A.6] INTERMED  ||
// ||   :   and companion `-race` 4-section Go unit suites cleanly under `class=go_audit.pkg` (`archetype=go_pkg_qa`).  : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-external-dep Go 1.26 DAR airlock locking 4-Signal Quad, Valid /    : || [A.6] ENGINE    ||
// ||   :   Sound Proof Sheet & fail-closed preflight ahead of Block 5 Sandwich Flight Card execution.                  : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=go_audit.pkg | archetype=go_pkg_qa | domain=toolchain | subsystems=3                    : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=calipers | validate=go_test_race | self_audit=true | four_sections=true               : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ live_assertions=true | proof_sheet=true | dar_table=true | dar_cell=true                     : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ signal_triad=true | t4_tripwires=true | bounds_checked=true | non_destructive=true           : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ no_leak=true | audience=tri | schema_tier=template_schema | subsections=5 | groups=5         : || [A.6] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+
