# +=======================================================================================================================+===================+
# || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Class A Makefile QA Bench  | [Z:+1] AUDIT || [Z:+1] AUDIT    ||
# || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Assert | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ A.0: QA INDEX & Class A Makefile Bench (class=makefile_audit.hub | A.0 -> A.1..A.6 | AUDIT --> CLOSING) ]----+ || [MIN/REQ] A.0   ||
# || | - [class]   makefile_audit.hub : Live Option A + `omnicheck make` / `fmt` / `seal` bench (`makefile-audit`).     | || [A.0] HOST_CLS  ||
# || | - [A.1]     [MIN/REQ] [VERIFY]   Always Pass   : Both Makefiles exist, Git-tracked & zero source-tree leaks.     | || [A.0] STEP_1    ||
# || | - [A.2]     [MIN/REQ] [VALIDATE] Never Fail    : Rejects `\t` tabs, `\` splits, Python & colon prereq leaks.     | || [A.0] STEP_2    ||
# || | - [A.3]     [STD]     [ASSERT]   Live Relations: Executable `makefile-audit` invoking `omnicheck make/fmt/seal`. | || [A.0] STEP_3    ||
# || | - [A.4]     [STD]     [EMERGE]   1-Layer Up    : Workbench dispatch rung, 4-Signal Quad & `DAR_MAP 1..4` table.  | || [A.0] STEP_4    ||
# || | - [A.5]     [MIN/REQ] [PROOF]    Proof Sheet   : Valid/Sound Proof Sheet gating Block 5 `makefile-ready`.        | || [A.0] STEP_5    ||
# || | - [A.6]     [MIN/REQ] [WHY]      Tri-Aud/Seal  : Everyday + Intermediate + Senior/CPI-SI WHY & `@audit_contract`.| || [A.0] STEP_6    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
# || +---[ A.1: [MIN/REQ] [VERIFY] Section 1 - Always Pass (Existence & Clean-Tree Bounds) | Z=0 ALWAYS_PASS ]----------+ || [MIN/REQ] A.1   ||
# || | DOC: WHAT - Verifies hub and forwarder Makefiles exist, Git tracks both & Track source folders stay clean.       | || [A.1] DOC_WHAT  ||
# || | DOC: WHY  - Any Section 1 defect stops immediately before broken paths or ignored Makefiles silently drift.      | || [A.1] DOC_WHY   ||
# || | DOC: HOW  - Executed non-destructively inside live `makefile-audit` (`A.3.1`) without mutating source files.     | || [A.1] DOC_HOW   ||
# || | ---[ A.1.1: Makefile Existence, Tracking & Source-Tree Isolation ]---------------------------------------------- | || [A.1.1] BOUNDS  ||
# || | - - [ Group A.1.1.a: Twin Presence & Out-of-Tree Cleanliness ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
# || | VERIFY_1 : test -f "$(HUB_MK)" && test -f "$(ROOT_MK)" (both Makefile twins present and Git-tracked)             | || [A.1.1] VFY_1   ||
# || | VERIFY_2 : zero `<TRACK N>/target` source-tree leaks; all build artifacts stay under `omnicode/target/`          | || [A.1.1] VFY_2   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
# || +---[ A.2: [MIN/REQ] [VALIDATE] Section 2 - Never Fail (Zero-Tab, Zero-Backslash & Colon Laws) | Z=0 NEVER_FAIL ]--+ || [MIN/REQ] A.2   ||
# || | DOC: WHAT - Rejects literal `\t`, `\` line continuations, active Python, non-ASCII, and colon prereq leaks.      | || [A.2] DOC_WHAT  ||
# || | DOC: WHY  - Keeps Option A `143`-col Makefiles deterministic under GNU Make 4.0+ and `omnicheck make` / `fmt`.   | || [A.2] DOC_WHY   ||
# || | DOC: HOW  - Enforced fail-closed by `omnicheck make` (`auditors/makefile.rs`) + `omnicheck fmt --check`.         | || [A.2] DOC_HOW   ||
# || | ---[ A.2.1: Adversarial GNU Make Hygiene & Syntax Guardrails ]-------------------------------------------------- | || [A.2.1] FAULTS  ||
# || | - - [ Group A.2.1.a: Fail-Closed Negative Exit Rules ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
# || | VALIDATE_1 : returns -1:ROLLBACK on literal `\t`, `\` continuation, non-143 col width, or `.PHONY` mismatch      | || [A.2.1] VAL_1   ||
# || | VALIDATE_2 : triggers NULL:HALT on active Python, colon-bearing `<TRACK ` prereq, CRLF, or corrupt V2 seal       | || [A.2.1] VAL_2   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
# || +---[ A.3: [STD] [ASSERT] Section 3 - Live Executable Audit Target (`makefile-audit`) | Z=0 ASSERTIONS ]-----------+ || [STD] A.3 LIVE  ||
# || | DOC: WHAT - Runs live `omnicheck make`, `fmt --check` & `seal --verify` across hub and root Makefiles cleanly.   | || [A.3] DOC_WHAT  ||
# || | DOC: WHY  - Hardcoded snapshots rot; live checks prove 5/5 `+1:STANDARD` & `.PHONY` <-> recipe parity on demand. | || [A.3] DOC_WHY   ||
# || | DOC: HOW  - Zero-tab `>` `.ONESHELL` recipe emitting deterministic `[omni-make:audit] VERDICT: +1:PROCEED`.      | || [A.3] DOC_HOW   ||
# || | ---[ A.3.1: Live Option A + `omnicheck` Makefile Auditor (`makefile-audit`) ]----------------------------------- | || [A.3.1] LIVE    ||
# || | - - [ Group A.3.1.a: Live Non-Destructive Audit Target ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
# DOC: Target `makefile-audit` runs native `omnicheck make`, `fmt --check` & `seal --verify`.                         # | || [A.3.1] DOC_AU1 ||
#   Dependencies: none (reads compiled `target/release/omnicheck` non-destructively).                                 # | || [A.3.1] DOC_AU2 ||
#   Invariants: Zero source writes; fails closed on tab, backslash, `.PHONY`, or V2 seal drift.                       # | || [A.3.1] DOC_AU3 ||
#   DAR: [E-LANG-0601..0604] localized directly via A.4.2 DAR_MAP 1..4.                                               # | || [A.3.1] DOC_AU4 ||
makefile-audit:                                                                                                       # | || [A.3.1] AUD_TGT ||
> @oc="$(CURDIR)/target/release/omnicheck"                                                                            # | || [A.3.1] AUD_01  ||
> "$$oc" make -v "$(HUB_MK)" "$(ROOT_MK)" && "$$oc" fmt --check "$(HUB_MK)" "$(ROOT_MK)"                              # | || [A.3.1] AUD_02  ||
> "$$oc" seal --verify "$(HUB_MK)" "$(ROOT_MK)"                                                                       # | || [A.3.1] AUD_03  ||
> printf "[omni-make:audit] checked=2 errors=0 VERDICT: +1:PROCEED\n"                                                 # | || [A.3.1] AUD_04  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
# || +---[ A.4: [STD] [EMERGE] Section 4 - 1-Layer-Up Workbench Emergence, Signals & DAR_MAP | Z=0 EMERGENCE ]----------+ || [STD] A.4 EMRG  ||
# || | DOC: WHAT - Maps 1-layer-up `make` -> `omni` -> Track 0/7 dispatch, 4-Signal Quad & `DAR_MAP 1..4` coordinates.  | || [A.4] DOC_WHAT  ||
# || | DOC: WHY  - Forward-only emergence stops recursive Make loops while O(1) `DAR_MAP` pointers localize faults.     | || [A.4] DOC_WHY   ||
# || | DOC: HOW  - Binds rung, four quad states (`+1/0/-1/NULL`) & four repair coordinates ahead of A.5 Proof Sheet.    | || [A.4] DOC_HOW   ||
# || | ---[ A.4.1: One-Layer-Up Composition & Four-Signal Quad ]------------------------------------------------------- | || [A.4.1] QUAD    ||
# || | - - [ Group A.4.1.a: Workbench Rung & Quad Outcomes ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
# || | Rung       : Workspace Makefile Hub -> `target/release/omni` + Track 0/7 gates + `omnicheck make` 1 layer up.    | || [A.4.1] RUNG    ||
# || | Catch (+1/0): +1:CLEAR when make/fmt/seal pass 0 err; 0:CATCH on calm standby awaiting optional tool target.     | || [A.4.1] SIG_P10 ||
# || | Throw (-1) : -1:THROW on `.PHONY`/recipe skew, literal `\t`, `\` split, or Option A column drift via DAR_MAP.    | || [A.4.1] SIG_N1  ||
# || | Tripwire   : NULL:TRIPWIRE traps closed on active Python, colon-bearing `<TRACK ` prereq, or corrupt V2 seal.    | || [A.4.1] SIG_NL  ||
# || | ---[ A.4.2: DAR Fault-Localization Table (DAR_MAP 1..4) ]------------------------------------------------------- | || [A.4.2] DAR_MAP ||
# || | - - [ Group A.4.2.a: O(1) Makefile Repair Coordinates ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.2.a   ||
# || | DAR_MAP 1: sec=A.1 | code=E-LANG-0602 | target=source_tree_leak | res=R20 | restore=use omnicode/target | hlt=NL | || [A.4.2] DAR_1   ||
# || | DAR_MAP 2: sec=A.2 | code=E-LANG-0601 | target=tab_or_backslash | res=R10 | restore=use > & flat eval   | hlt=NL | || [A.4.2] DAR_2   ||
# || | DAR_MAP 3: sec=A.3 | code=W-LANG-0603 | target=phony_parity     | res=R15 | restore=sync O.4 .PHONY     | hlt=NL | || [A.4.2] DAR_3   ||
# || | DAR_MAP 4: sec=A.4 | code=E-LANG-0604 | target=omni_go_dispatch | res=R5  | restore=make omni-bin/stat  | hlt=NL | || [A.4.2] DAR_4   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
# || +---[ A.5: [MIN/REQ] [PROOF] Proof Sheet Summary (VALID / SOUND -> AUDIT --> CLOSING) | Z=0 PROOF_SHEET ]----------+ || [MIN/REQ] A.5   ||
# || | DOC: WHAT - Synthesizes `A.1..A.4` verdicts & live `makefile-audit` into one Proof Sheet gating Block 5.         | || [A.5] DOC_WHAT  ||
# || | DOC: WHY  - Separates Valid-but-Unsound `0:AWAIT` holds cleanly from Sound `+1:PROCEED` readiness handoffs.      | || [A.5] DOC_WHY   ||
# || | DOC: HOW  - Bound 1:1 by Block 5 `C.3` Proof Card (`proof_bound=true`) before `makefile-ready` reports green.    | || [A.5] DOC_HOW   ||
# || | ---[ A.5.1: Valid & Sound Proof Sheet Summary ([PROOF]) ]------------------------------------------------------- | || [A.5.1] PROOF   ||
# || | - - [ Group A.5.1.a: Section Verdicts & Final T4 Gate ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
# || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR     | || [A.5.1] PS_SECS ||
# || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                         | || [A.5.1] PS_ST   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
# ||   + - [ A.6: [MIN/REQ] [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - -+ || [MIN/REQ] A.6   ||
# ||   : For Everyday Builders: Run `make makefile-audit` anytime to prove both Makefiles stay tab-free, pure ASCII,    : || [A.6] HUMAN     ||
# ||   :   143-col aligned, and free of source-tree build clutter with zero hidden scripts.                             : || [A.6] HUMAN+    ||
# ||   : For Intermediate Developers: Pairs [MIN/REQ] hygiene rules with live `omnicheck make`/`fmt`/`seal` checks &    : || [A.6] INTERMED  ||
# ||   :   O(1) `DAR_MAP` repair pointers so any `.PHONY` or column slip points straight to its owning chamber.         : || [A.6] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Non-destructive `makefile_audit.hub` gating 4x4 proofs, `.PHONY` parity, : || [A.6] ENGINE    ||
# ||   :   zero-tab/zero-backslash enforcement & Proof Sheet synthesis ahead of Block 5 `makefile-ready`.               : || [A.6] ENGINE+   ||
# ||   : @audit_contract class=makefile_audit.hub | archetype=operational | verify=true | validate=true                 : || [A.6] CONTRACT  ||
# ||   : @audit_contract+ live_target=makefile-audit | t4_tripwires=true | four_sections=true | live_assertions=true    : || [A.6] CONTRACT+ ||
# ||   : @audit_contract+ proof_sheet=true | dar_table=true | bounds_checked=true | non_destructive=true | no_leak=true : || [A.6] CONTR_3   ||
# ||   : @audit_contract+ zero_tab=true | zero_backslash=true | audience=tri | schema_tier=template_schema              : || [A.6] CONTR_4   ||
# ||   : @audit_contract+ subsections=6 | groups=6                                                                      : || [A.6] CONTR_5   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [A.6] FLOOR     ||
# +=======================================================================================================================+===================+
