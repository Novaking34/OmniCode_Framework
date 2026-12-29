# +=======================================================================================================================+===================+
# || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING | HUB      | [Z:+1] CLOSE || [Z:+1] CLOSING  ||
# || Level 2 Rooms: [C.0] Index | [C.1] PLAY [EXEC] | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS         || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ C.0: CLOSING INDEX (class=makefile_closing.hub | PLAY->PROJECT->RECORD->COMMIT->WITNESS) | Z=0 T4 PORT ]-----+ || [MIN/REQ] C.0   ||
# || | - [class]   makefile_closing.hub : Live hub readiness port (`makefile-ready`, `OMNI_MK_POS_*`, Proof Card, Key). | || [C.0] HOST_CLS  ||
# || | - [C.1]     [MIN/REQ] [PLAY] [EXEC] : Live `makefile-ready` probe depending on `makefile-audit` & firewall lock. | || [C.0] ITEM_1    ||
# || | - [C.2]     [STD]     [PROJECT]     : Four safe-stop `OMNI_MK_POS_*` exits & Double-Rail reverse-walk policy.    | || [C.0] ITEM_2    ||
# || | - [C.3]     [MIN/REQ] [RECORD]      : Proof Card binding Body verbs + `A.5` Proof Sheet & out-of-tree clean law. | || [C.0] ITEM_3    ||
# || | - [C.4]     [MIN/REQ] [COMMIT]      : Commit Law gate (`pass_on` | `rest` only) & verified `@closing_contract`.  | || [C.0] ITEM_4    ||
# || | - [C.5]     [MIN/REQ] [WITNESS]     : Tri-Audience `WHY`, 4 witness statements & `@scripture_third_key`.         | || [C.0] ITEM_5    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
# || +---[ C.1: [MIN/REQ] [PLAY] [EXEC] Live Makefile Readiness Probe (`makefile-ready`) | Z=0 EXEC ]-------------------+ || [MIN/REQ] C.1   ||
# || | DOC: WHAT - Runs live `makefile-ready` gated by `makefile-audit`, verifies firewall vars & prints Proof banner.  | || [C.1] DOC_WHAT  ||
# || | DOC: WHY  - Proves zero-tab prefix, strict bash shell, default `FLR` & firewall locks live in one command.       | || [C.1] DOC_WHY   ||
# || | DOC: HOW  - Checks `OMNI_MK_PYTHON_ALLOWED`/`ALLOW_FETCH` == `false` and emits `[omni-make:ready] +1:PROCEED`.   | || [C.1] DOC_HOW   ||
# || | ---[ C.1.1: Live Closing Readiness Probe (`makefile-ready`) ]--------------------------------------------------- | || [C.1.1] READY   ||
# || | - - [ Group C.1.1.a: Firewall Verification & Readiness Banner ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
# DOC: Target `makefile-ready` verifies firewall pins after `makefile-audit` clears green.                            # | || [C.1.1] DOC_RD1 ||
#   Dependencies: `makefile-audit` (Sandwich-Effect gate before declaring readiness).                                 # | || [C.1.1] DOC_RD2 ||
#   Invariants: Exits 0 strictly when Python/Fetch locks remain `false` and audit passes.                             # | || [C.1.1] DOC_RD3 ||
#   DAR: [E-LANG-0602 | Rollback] on firewall mutation; [E-LANG-0604 | Halt] on audit trip.                           # | || [C.1.1] DOC_RD4 ||
makefile-ready: makefile-audit                                                                                        # | || [C.1.1] RDY_TGT ||
> @if [ "$(OMNI_MK_PYTHON_ALLOWED)" != "false" ] || [ "$(OMNI_MK_ALLOW_FETCH)" != "false" ]; then                     # | || [C.1.1] RDY_01  ||
>     printf "[omni-make:ready] -1:ROLLBACK firewall mutated\n"; exit 1                                               # | || [C.1.1] RDY_02  ||
> fi                                                                                                                  # | || [C.1.1] RDY_03  ||
> printf "[omni-make:ready] +1:PROCEED status=TEMPLATE_MAKEFILE_HUB_SEALED\n"                                         # | || [C.1.1] RDY_04  ||
> printf "  prefix=%s shell=%s flr=%s\n" "$(.RECIPEPREFIX)" "$(SHELL)" "$(FLR)"                                       # | || [C.1.1] RDY_05  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
# || +---[ C.2: [STD] [PROJECT] Safe-Stop 4 Exits & Double-Rail Diagnostics (`OMNI_MK_POS_*`) | Z=0 PROJECT ]-----------+ || [STD] C.2 PROJ  ||
# || | DOC: WHAT - Projects Block 4 proof onto 4 safe-stop `OMNI_MK_POS_*` exits & top-down/bottom-up Double-Rail walk. | || [C.2] DOC_WHAT  ||
# || | DOC: WHY  - Safe stopping comes first; Single HALT shifts cleanly to `0:AWAIT` while Double HALT locks hub.      | || [C.2] DOC_WHY   ||
# || | DOC: HOW  - Wraps each `OMNI_MK_POS_*` binding in `$(eval ...)` so trailing `# | ||` pillars never add spaces.   | || [C.2] DOC_HOW   ||
# || | ---[ C.2.1: Quad-State Safe-Stop Exit Positions (`OMNI_MK_POS_*`) ]--------------------------------------------- | || [C.2.1] EXITS   ||
# || | - - [ Group C.2.1.a: Proceed, Await, Rollback & Halt Positions ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.2.1.a   ||
# DOC: Safe-stop T4 hub exit labels wrapped in $(eval ...) (DAR [E-LANG-0601..0604]).                                 # | || [C.2.1] DOC_EX1 ||
$(eval OMNI_MK_POS_PROCEED := +1:PROCEED -> all verbs, 143-col Option A & V2 seal green)                              # | || [C.2.1] POS_1   ||
$(eval OMNI_MK_POS_AWAIT := 0:AWAIT -> workbench rests armed awaiting next milestone or target)                       # | || [C.2.1] POS_2   ||
$(eval OMNI_MK_POS_ROLLBACK := -1:ROLLBACK -> Closing <-- Audit catches tab/bslash/phony drift)                       # | || [C.2.1] POS_3   ||
$(eval OMNI_MK_POS_HALT := NULL:HALT -> colon prereq leak, active Python, or Double HALT locks)                       # | || [C.2.1] POS_4   ||
# || | ---[ C.2.2: Double-Rail Reverse Walk Diagnostics ]-------------------------------------------------------------- | || [C.2.2] RAILS   ||
# || | - - [ Group C.2.2.a: Forward Intent & Bounded Reverse Walk ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.2.2.a   ||
# || | RAILS : rail_mode=double_rail | forward=Audit --> Closing | reverse=Closing <-- Audit (stopping at Block 2/1)    | || [C.2.2] RAIL_LN ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
# || +---[ C.3: [MIN/REQ] [RECORD] Proof Card & Command-Base Cleanliness Boundary | Z=0 RECORD ]------------------------+ || [MIN/REQ] C.3   ||
# || | DOC: WHAT - Binds Block 3 verb roster & Block 4 `A.5` Proof Sheet into one Proof Card without source writes.     | || [C.3] DOC_WHAT  ||
# || | DOC: WHY  - Keeps isolated build caches warm (`target/`) and Track source directories strictly pristine.         | || [C.3] DOC_WHY   ||
# || | DOC: HOW  - Records `PROOF_CARD` status & out-of-tree target boundary bound 1:1 to Block 4 `t4_verdict`.         | || [C.3] DOC_HOW   ||
# || | ---[ C.3.1: Workspace Hub Proof Card & Clean-Tree Rule ]-------------------------------------------------------- | || [C.3.1] CARD    ||
# || | - - [ Group C.3.1.a: Proof Binding & Out-of-Tree Boundary ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
# || | PROOF_CARD  : proof_sheet=Block 4 A.5 (VALID+SOUND) | t4_state=+1:PROCEED | status=TEMPLATE_MAKEFILE_HUB_SEALED  | || [C.3.1] PCARD   ||
# || | RECONCILE   : METADATA <-> OPENING <-> BODY <-> AUDIT <-> CLOSING | conductor=target/release/omni                | || [C.3.1] RECON   ||
# || | CLEAN_RULE  : Every target delegates to `target/release/omni` or `CARGO_TARGET_DIR`; zero writes inside Tracks.  | || [C.3.1] CLEAN   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
# ||   + - [ C.4: [MIN/REQ] [COMMIT] Final Commit Check & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [MIN/REQ] C.4   ||
# ||   : Commit Law: Commits ONLY when pass_on (+1:PROCEED) or settled at rest (0:AWAIT); refuses -1/NULL back to B1.   : || [C.4] CMT_LAW   ||
# ||   : @closing_contract class=makefile_closing.hub | archetype=operational | role=workspace_hub | t4_state=+1:PROCEED: || [C.4] CONTRACT  ||
# ||   : @closing_contract+ t4_positions=4 | double_rail=true | proof_bound=true | commit_mode=pass_on                  : || [C.4] CONTRACT+ ||
# ||   : @closing_contract+ zero_tab=true | zero_backslash=true | witness_states=4 | third_key=true | no_leak=true      : || [C.4] CONTR_3   ||
# ||   : @closing_contract+ audience=tri | schema_tier=template_schema | subsections=4 | groups=4                       : || [C.4] CONTR_4   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [C.4] FLOOR     ||
# ||   + - [ C.5: [MIN/REQ] [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - + || [MIN/REQ] C.5   ||
# ||   : For Everyday Builders: Confirms `make makefile-ready` passes all safety checks, lists four clear stop states,  : || [C.5] HUMAN     ||
# ||   :   and locks the hub shut with a verified ALGO-02 V2 Scripture witness.                                         : || [C.5] HUMAN+    ||
# ||   : For Intermediate Developers: Chains `makefile-ready: makefile-audit` so closing readiness never claims green   : || [C.5] INTERMED  ||
# ||   :   unless Block 4's `omnicheck make`, `fmt`, and `seal` verification pass first.                                : || [C.5] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Hosts `makefile_closing.hub` live `[EXEC]` readiness port, Double-Rail   : || [C.5] ENGINE    ||
# ||   :   safe-stop variables, Proof Card binding, zero Block 1..4 leakage & V2 triadic witness sealing.               : || [C.5] ENGINE+   ||
# ||   : - witness_proceed  (+1:PROCEED)  : All verbs, `makefile-audit` (0 err) & `omnicheck make`/`fmt`/`seal` green.  : || [C.5] WIT_P1    ||
# ||   : - witness_await    (0:AWAIT)     : Hub rests cleanly at standby awaiting next workbench milestone or target.   : || [C.5] WIT_0     ||
# ||   : - witness_rollback (-1:ROLLBACK) : Double-Rail reverse walk catches tab, backslash, `.PHONY`, or column drift. : || [C.5] WIT_N1    ||
# ||   : - witness_halt     (NULL:HALT)   : Colon-path prereq leak, active Python, or broken V2 seal locks workbench.   : || [C.5] WIT_NULL  ||
# ||   : @scripture_third_key <Book Chapter:Verse> (<open:WEB|close:KJV>) [<THIRD_COORD>]                               : || [C.5] 3RD_KEY   ||
# ||   :   "<Exact Track 3 .txt verse text of derived 3rd key witness>"                                                 : || [C.5] 3RD_TXT   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [C.5] FLOOR     ||
# +=======================================================================================================================+===================+
