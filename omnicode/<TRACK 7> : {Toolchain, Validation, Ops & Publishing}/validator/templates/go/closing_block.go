// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=go_closing.pkg | role=library_package | AUDIT --> CLOSING) | Z=0 T4 PORT ]--------+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `BuildTemplateFlightCard`, `Execute*`, `IsTemplateReady`.        | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : Live Double-Rail / Tryte5 projectors + 4 safe-stop positions.    | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `TemplateModuleID`, `TemplateSealed` & Block 4 A.5 proof ref.    | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `CanCommitTemplate`, `CommitTemplateCfg` & closing contract.     | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Flight Card, Execution & Readiness Probes | Z=0 EXEC ]-------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `TemplateTriadGate` first, stamps `TemplateFlightCard` & exposes readiness probes.     | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect guarantees no Block 3 output commits until Block 4 clears `>= StatusAwait`.         | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `BuildTemplateFlightCard`, `ExecuteTemplateProcedure`, `IsTemplateReady` & `TemplateStatusLabel`.   | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Flight Card & Audit-Gated Execution Port ([MIN/REQ]) ]---------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Execution & Non-Panicking Readiness Handshake ] - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
// BuildTemplateFlightCard populates a TemplateFlightCard once (1x) from Block 4 A.5 Proof Sheet.                    // | || [C.1] DOC_FC    ||
//   Parameters: cfg - optional pointer to caller TemplateCfg.                                                       // | || [C.1] DOC_FC2   ||
//   Returns: TemplateFlightCard with BatonMask=0x01 strictly when ps.EarnedBaton != 0.                              // | || [C.1] DOC_FC3   ||
//   Invariants: Evaluates BuildTemplateProofSheet once (1x); zero double preflight.                                 // | || [C.1] DOC_FC4   ||
//   DAR: Carries EscalationCode for [E-LANG-0302 | Rollback] or [E-LANG-0304 | Halt].                               // | || [C.1] DOC_FC5   ||
func BuildTemplateFlightCard(cfg *TemplateCfg) TemplateFlightCard {                                                  // | || [C.1] FN_FC     ||
    norm, prov := NormalizeCfgWithProv(cfg)                                                                          // | || [C.1] FC_NORM   ||
    ps := BuildTemplateProofSheet(cfg)                                                                               // | || [C.1] FC_GATE   ||
    ready := ps.EarnedBaton != 0                                                                                     // | || [C.1] FC_RDY    ||
    card := TemplateFlightCard{                                                                                      // | || [C.1] FC_LIT    ||
        DarCode:    uint32(ps.EscalationCode),                                                                       // | || [C.1] FC_DAR    ||
        MacroCPI:   ps.Sec2Validate,                                                                                 // | || [C.1] FC_MC     ||
        MicroSI:    ps.T4Verdict,                                                                                    // | || [C.1] FC_MS     ||
        Provenance: prov,                                                                                            // | || [C.1] FC_PRV    ||
    }                                                                                                                // | || [C.1] FC_END    ||
    if ready {                                                                                                       // | || [C.1] FC_IFOK   ||
        card.Resolved = norm                                                                                         // | || [C.1] FC_RES    ||
        card.BatonMask = 0x01                                                                                        // | || [C.1] FC_BATON  ||
    }                                                                                                                // | || [C.1] FC_ENDIF  ||
    return card                                                                                                      // | || [C.1] FC_RET    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
// ExecuteTemplateProcedure gates execution once (1x) through Block 4 A.5 BuildTemplateProofSheet.                   // | || [C.1] DOC_EX    ||
//   Parameters: cfg - optional pointer to caller TemplateCfg.                                                       // | || [C.1] DOC_EX2   ||
//   Returns: (TemplateCfg, nil) on earned baton, or (zero, ErrTemplateFault) on refusal.                            // | || [C.1] DOC_EX3   ||
//   Invariants: Sandwich-Effect gate refusing execution whenever EarnedBaton == 0.                                  // | || [C.1] DOC_EX4   ||
//   DAR: [E-LANG-0302 | Rollback] or [E-LANG-0304 | Halt] mapped via ErrTemplateFault.                              // | || [C.1] DOC_EX5   ||
func ExecuteTemplateProcedure(cfg *TemplateCfg) (TemplateCfg, error) {                                               // | || [C.1] FN_EX     ||
    ps := BuildTemplateProofSheet(cfg)                                                                               // | || [C.1] EX_GATE   ||
    if ps.EarnedBaton != 0 {                                                                                         // | || [C.1] EX_OKCHK  ||
        return NormalizeCfg(cfg), nil                                                                                // | || [C.1] EX_OK     ||
    }                                                                                                                // | || [C.1] EX_END    ||
    return TemplateCfg{}, ErrTemplateFault                                                                           // | || [C.1] EX_ERR    ||
}                                                                                                                    // | || [C.1] FN_EXE    ||
// IsTemplateReady returns true when BuildTemplateProofSheet(nil) earns a non-zero baton (1x).                       // | || [C.1] DOC_RDY   ||
//   Parameters: none (evaluates nominal fallback readiness once).                                                   // | || [C.1] DOC_RDY2  ||
//   Returns: true when EarnedBaton != 0, else false.                                                                // | || [C.1] DOC_RDY3  ||
//   Invariants: Non-panicking, read-only O(1) readiness probe.                                                      // | || [C.1] DOC_RDY4  ||
//   DAR: Returns false on [E-LANG-0304 | Tryte5 243/0xF3 Halt] preflight failure.                                   // | || [C.1] DOC_RDY5  ||
func IsTemplateReady() bool {                                                                                        // | || [C.1] FN_RDY    ||
    return BuildTemplateProofSheet(nil).EarnedBaton != 0                                                             // | || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
// TemplateStatusLabel returns "READY" or "UNAVAILABLE" for lightweight startup diagnostics.                         // | || [C.1] DOC_STS   ||
//   Parameters: none (delegates directly to IsTemplateReady).                                                       // | || [C.1] DOC_STS2  ||
//   Returns: "READY" on earned baton, else "UNAVAILABLE".                                                           // | || [C.1] DOC_STS3  ||
//   Invariants: Pure status formatter with zero side effects.                                                       // | || [C.1] DOC_STS4  ||
//   DAR: Emits "UNAVAILABLE" whenever [E-LANG-0304 | Halt] trips.                                                   // | || [C.1] DOC_STS5  ||
func TemplateStatusLabel() string {                                                                                  // | || [C.1] FN_STS    ||
    if IsTemplateReady() {                                                                                           // | || [C.1] STS_CHK   ||
        return "READY"                                                                                               // | || [C.1] STS_OK    ||
    }                                                                                                                // | || [C.1] STS_END   ||
    return "UNAVAILABLE"                                                                                             // | || [C.1] STS_BAD   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects Block 4 proof onto 4 safe-stop T4 positions and Macro CPI- <-> Micro -SI diagnostics.      | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping comes first so callers observe exact exit states without silent fallback masking.     | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Non-`+1:PROCEED` outcomes reverse-walk `Closing <-- Audit <-- Body` back to Block 2/1 ruler.        | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Double-Rail Walk ([MIN/REQ]) ]---------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits & Reverse-Walk Rails ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Verified +1:STANDARD 0-dep Go package: go vet + -race tests & FlightCard green )    | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Clean fallback mode or 0:MINIMAL / -1:OUTDATED transition holding calmly at rest )  | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Failing bounds, leaked external deps/CGO, or dishonest contract -> Closing <-- QA ) | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Broken static caliper or failed PreflightTemplate locks package closed for review ) | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
// ProjectTemplateRailLabel projects a TemplateFlightCard onto its Double-Rail posture string.                       // | || [C.2] DOC_PRL   ||
//   Parameters: card - value copy of TemplateFlightCard from BuildTemplateFlightCard.                               // | || [C.2] DOC_PRL2  ||
//   Returns: "CLEAR:PROCEED", "CLEAR:AWAIT", "THROW:ROLLBACK", or "TRIP:HALT".                                      // | || [C.2] DOC_PRL3  ||
//   Invariants: Pure total function over (MacroCPI, MicroSI); never panics.                                         // | || [C.2] DOC_PRL4  ||
//   DAR: Maps [E-LANG-0304 | Halt] -> "TRIP:HALT", [E-LANG-0302 | Rollback] -> "THROW:ROLLBACK".                    // | || [C.2] DOC_PRL5  ||
func ProjectTemplateRailLabel(card TemplateFlightCard) string {                                                      // | || [C.2] FN_PRL    ||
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
// ProjectTemplateTryte5 projects a TemplateFlightCard onto its Track 0 Tryte5 sentinel (243..249).                  // | || [C.2] DOC_PT5   ||
//   Parameters: card - value copy of TemplateFlightCard to project onto Tryte5.                                     // | || [C.2] DOC_PT52  ||
//   Returns: 246 (PROCEED), 245 (AWAIT), 249 (ROLLBACK), or 243 (HALT).                                             // | || [C.2] DOC_PT53  ||
//   Invariants: Pure total mapping aligned to Track 0 Tryte5 sentinel table.                                        // | || [C.2] DOC_PT54  ||
//   DAR: Maps [E-LANG-0304] -> 243, [E-LANG-0302] -> 249, [W-LANG-0303] -> 245.                                     // | || [C.2] DOC_PT55  ||
func ProjectTemplateTryte5(card TemplateFlightCard) uint8 {                                                          // | || [C.2] FN_PT5    ||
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
// || | DOC: WHAT - Publishes `TemplateModuleID` matching Block 1 `@id` and `TemplateSealed` earned joint baton.        | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives upper Go packages an O(1) compile-time baton and unique telemetry identity string.            | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of commit verification.    | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity Constant & Earned Baton ([MIN/REQ]) ]---------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Module ID & Sealed Baton ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
// TemplateModuleID publishes the dot-separated module identity matching Block 1 @id.                                // | || [C.3] DOC_ID    ||
const TemplateModuleID string = "omnicode.trackN.layer.template"                                                     // | || [C.3] SEAL_ID   ||
// TemplateSealed is the earned compile-time joint baton certifying Block 1..5 closure (1).                          // | || [C.3] DOC_SLD   ||
const TemplateSealed uint32 = 1                                                                                    // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law via `CanCommitTemplate` / `CommitTemplateCfg` and declares `@closing_contract`. | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Ensures normalized configs commit ONLY on verified `+1:PROCEED` or `0:AWAIT` with earned baton.     | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `CanCommitTemplate` checks POD pins in O(1); `CommitTemplateCfg` returns `(TemplateCfg, error)`.    | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Config Emitter ([STD]) ]--------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On / Rest Predicate & Atomic Commit Gate ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
// CanCommitTemplate returns true strictly when card satisfies Commit Law invariants cleanly.                        // | || [C.4] DOC_CAN   ||
//   Parameters: card - value copy of TemplateFlightCard seeking commit clearance.                                   // | || [C.4] DOC_CAN2  ||
//   Returns: true iff TemplateSealed==1, BatonMask!=0, DarCode==0, MacroCPI>0, MicroSI>=0 & pad==0.                 // | || [C.4] DOC_CAN3  ||
//   Invariants: Pure O(1) Commit Law predicate; never mutates state.                                                // | || [C.4] DOC_CAN4  ||
//   DAR: Refusal triggers [E-LANG-0302 | Rollback] or [E-LANG-0304 | Halt] in CommitTemplateCfg.                    // | || [C.4] DOC_CAN5  ||
func CanCommitTemplate(card TemplateFlightCard) bool {                                                               // | || [C.4] FN_CAN    ||
    return TemplateSealed == 1 && TemplateModuleID != "" &&                                                          // | || [C.4] CAN_SLD   ||
        card.BatonMask != 0 && card.DarCode == 0 &&                                                                  // | || [C.4] CAN_BTN   ||
        card.MacroCPI > 0 && card.MicroSI >= int8(StatusAwait) && card.Reserved == 0                               // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
// CommitTemplateCfg verifies CanCommitTemplate before emitting the resolved TemplateCfg.                            // | || [C.4] DOC_CMT   ||
//   Parameters: card - value copy of TemplateFlightCard produced by BuildTemplateFlightCard.                        // | || [C.4] DOC_CMT2  ||
//   Returns: (card.Resolved, nil) on pass_on/rest, or (zero, ErrTemplateFault) on refusal.                          // | || [C.4] DOC_CMT3  ||
//   Invariants: Atomic Commit Law gate blocking unverified downstream config promotion.                             // | || [C.4] DOC_CMT4  ||
//   DAR: [E-LANG-0302 | Rollback] / [E-LANG-0304 | Halt] on Commit Law refusal.                                     // | || [C.4] DOC_CMT5  ||
func CommitTemplateCfg(card TemplateFlightCard) (TemplateCfg, error) {                                               // | || [C.4] FN_CMT    ||
    if !CanCommitTemplate(card) {                                                                                    // | || [C.4] CMT_CHK   ||
        return TemplateCfg{}, ErrTemplateFault                                                                       // | || [C.4] CMT_ERR   ||
    }                                                                                                                // | || [C.4] CMT_END   ||
    return card.Resolved, nil                                                                                      // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to Block 1 ruler.      | || [C.4] CMT_LAW   ||
// || | @closing_contract class=go_closing.pkg | archetype=go_closing_port | role=library_package                       | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=pkg_exec | flight_card=true | readiness_probe=true | module_id=true                | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ zero_deps=true | cgo=false | no_leak=true | audience=tri | schema_tier=template_schema       | || [C.4] CONTR_5   ||
// || | @closing_contract+ subsections=4 | groups=4                                                                     | || [C.4] CONTR_6   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Runs safety checks first, stamps a Flight Card, and states four clear outcomes.        : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Pairs Double-Rail Macro/Micro reporting, Sandwich execution, readiness probes,   : || [C.5] INTERMED  ||
// ||   :   and 4-level Subsection->Group closing contracts at `+1:STANDARD` across both BlockUnit and WholeFile.       : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-external-dep Go 1.26 Block 5 port publishing `TemplateModuleID`,   : || [C.5] ENGINE    ||
// ||   :   `TemplateSealed`, `TemplateFlightCard` & derived ALGO-02 V2 3rd key with zero CGO or test leakage.          : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Calipers, preflight & triad gate clear; TemplateFlightCard commits live.   : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Fallback ladder holds calmly at rest with zero panic or external I/O.      : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk Closing <-- Audit <-- Body isolates bad rev or corridor cap.  : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken caliper or failed PreflightTemplate locks package closed safely.    : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key <Book Chapter:Verse> (<open:WEB|close:KJV>) [<THIRD_COORD>]                              : || [C.5] 3RD_KEY   ||
// ||   :   "<Exact Track 3 .txt verse text of derived 3rd key witness>"                                                : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
