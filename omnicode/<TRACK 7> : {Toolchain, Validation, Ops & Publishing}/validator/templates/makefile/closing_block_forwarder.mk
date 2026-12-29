# +=======================================================================================================================+===================+
# || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING | ROOT     | [Z:+1] CLOSE || [Z:+1] CLOSING  ||
# || Level 2 Rooms: [C.0] Index | [C.1] PLAY [EXEC] | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS         || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ C.0: CLOSING INDEX (class=makefile_closing.forwarder | PLAY->PROJECT->RECORD->COMMIT->WITNESS) | Z=0 PORT ]--+ || [MIN/REQ] C.0   ||
# || | - [class]   makefile_closing.forwarder : Delegated root closing port (`makefile-ready`, `OMNI_ROOT_MK_POS_*`).   | || [C.0] HOST_CLS  ||
# || | - [C.1]     [MIN/REQ] [PLAY] [EXEC] : Delegates `make makefile-ready` cleanly into `omnicode/Makefile` Block 5.  | || [C.0] ITEM_1    ||
# || | - [C.2]     [STD]     [PROJECT]     : Four safe-stop `OMNI_ROOT_MK_POS_*` exits & Double-Rail diagnostics.       | || [C.0] ITEM_2    ||
# || | - [C.3]     [MIN/REQ] [RECORD]      : Proof Card synced with `TEMPLATE_ROOT_MAKEFILE_SEALED` & dry delegation.   | || [C.0] ITEM_3    ||
# || | - [C.4]     [MIN/REQ] [COMMIT]      : Commit Law gate (`pass_on` | `rest` only) & verified `@closing_contract`.  | || [C.0] ITEM_4    ||
# || | - [C.5]     [MIN/REQ] [WITNESS]     : Tri-Audience `WHY`, 4 witness statements & `@scripture_third_key`.         | || [C.0] ITEM_5    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
# || +---[ C.1: [MIN/REQ] [PLAY] [EXEC] Delegated Readiness Port (`make makefile-ready`) | Z=0 PLAY ]-------------------+ || [MIN/REQ] C.1   ||
# || | DOC: WHAT - Routes `make makefile-ready` from repository root into `omnicode/Makefile` Block 5 via `B.1.1`.      | || [C.1] DOC_WHAT  ||
# || | DOC: WHY  - Keeps root forwarder completely dry (`1` rule) while exposing live `+1:PROCEED` readiness at root.   | || [C.1] DOC_WHY   ||
# || | DOC: HOW  - `makefile-ready` lives in `$(OMNI_TARGETS)` (`O.3`) and executes inside `omnicode/` cleanly.         | || [C.1] DOC_HOW   ||
# || | ---[ C.1.1: Delegated Hub Readiness Handshake (`make makefile-ready`) ]----------------------------------------- | || [C.1.1] READY   ||
# || | - - [ Group C.1.1.a: Root-to-Hub Readiness Port ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
# || | READY_PORT : make makefile-ready -> delegates via `B.1.1` to `[omni-make:ready] +1:PROCEED` inside `omnicode/`   | || [C.1.1] PORT    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
# || +---[ C.2: [STD] [PROJECT] Safe-Stop 4 Exits & Double-Rail Diagnostics (`OMNI_ROOT_MK_POS_*`) | Z=0 PROJECT ]------+ || [STD] C.2 PROJ  ||
# || | DOC: WHAT - Projects Block 4 proof onto 4 safe-stop `OMNI_ROOT_MK_POS_*` exits & Double-Rail reverse walk.       | || [C.2] DOC_WHAT  ||
# || | DOC: WHY  - Safe stopping comes first; Single HALT shifts cleanly to `0:AWAIT` while Double HALT locks gateway.  | || [C.2] DOC_WHY   ||
# || | DOC: HOW  - Wraps each `OMNI_ROOT_MK_POS_*` binding in `$(eval ...)` so trailing `# | ||` never pads spaces.     | || [C.2] DOC_HOW   ||
# || | ---[ C.2.1: Quad-State Root Forwarder Exit Positions (`OMNI_ROOT_MK_POS_*`) ]----------------------------------- | || [C.2.1] EXITS   ||
# || | - - [ Group C.2.1.a: Proceed, Await, Rollback & Halt Positions ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.2.1.a   ||
# DOC: Safe-stop T4 root forwarder exit labels wrapped in $(eval ...) (DAR [E-LANG-0601..0604]).                      # | || [C.2.1] DOC_EX1 ||
$(eval OMNI_ROOT_MK_POS_PROCEED := +1:PROCEED -> all verbs forwarded, 143-col Option A & V2 green)                    # | || [C.2.1] POS_1   ||
$(eval OMNI_ROOT_MK_POS_AWAIT := 0:AWAIT -> root gateway rests armed awaiting next milestone)                         # | || [C.2.1] POS_2   ||
$(eval OMNI_ROOT_MK_POS_ROLLBACK := -1:ROLLBACK -> Closing <-- Audit catches tab/bslash/list drift)                   # | || [C.2.1] POS_3   ||
$(eval OMNI_ROOT_MK_POS_HALT := NULL:HALT -> duplicated Track recipe, Python, or Double HALT locks)                   # | || [C.2.1] POS_4   ||
# || | ---[ C.2.2: Double-Rail Reverse Walk Diagnostics ]-------------------------------------------------------------- | || [C.2.2] RAILS   ||
# || | - - [ Group C.2.2.a: Forward Intent & Bounded Reverse Walk ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.2.2.a   ||
# || | RAILS : rail_mode=double_rail | forward=Audit --> Closing | reverse=Closing <-- Audit (stopping at Block 2/1)    | || [C.2.2] RAIL_LN ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
# || +---[ C.3: [MIN/REQ] [RECORD] Proof Card & Root Delegation Boundary | Z=0 RECORD ]---------------------------------+ || [MIN/REQ] C.3   ||
# || | DOC: WHAT - Binds Block 4 `A.5` Proof Sheet and `omnicode/Makefile` hub into one root Proof Card record.         | || [C.3] DOC_WHAT  ||
# || | DOC: WHY  - Guarantees zero recipe duplication at repo root while keeping sibling repos cleanly isolated.        | || [C.3] DOC_WHY   ||
# || | DOC: HOW  - Records `PROOF_CARD` metadata & single-hub delegation invariant bound 1:1 to Block 4 proof.          | || [C.3] DOC_HOW   ||
# || | ---[ C.3.1: Root Forwarder Proof Card & Delegation Law ]-------------------------------------------------------- | || [C.3.1] CARD    ||
# || | - - [ Group C.3.1.a: Proof Binding & Single-Hub Boundary ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
# || | PROOF_CARD  : proof_sheet=Block 4 A.5 (VALID+SOUND) | t4_state=+1:PROCEED | status=TMPL_ROOT_MAKEFILE_SEALED     | || [C.3.1] PCARD   ||
# || | RECONCILE   : METADATA <-> OPENING <-> BODY <-> AUDIT <-> CLOSING | hub=omnicode/Makefile                        | || [C.3.1] RECON   ||
# || | CLEAN_RULE  : Zero recipe duplication; every verb flows through `omnicode/Makefile` into `target/release/omni`.  | || [C.3.1] CLEAN   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
# ||   + - [ C.4: [MIN/REQ] [COMMIT] Final Commit Check & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [MIN/REQ] C.4   ||
# ||   : Commit Law: Commits ONLY when pass_on (+1:PROCEED) or settled at rest (0:AWAIT); refuses -1/NULL back to B1.   : || [C.4] CMT_LAW   ||
# ||   : @closing_contract class=makefile_closing.forwarder | archetype=operational | role=root_gateway                 : || [C.4] CONTRACT  ||
# ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | proof_bound=true                  : || [C.4] CONTRACT+ ||
# ||   : @closing_contract+ commit_mode=pass_on | zero_tab=true | zero_backslash=true | zero_duplication=true           : || [C.4] CONTR_3   ||
# ||   : @closing_contract+ witness_states=4 | third_key=true | no_leak=true | audience=tri                             : || [C.4] CONTR_4   ||
# ||   : @closing_contract+ schema_tier=template_schema | subsections=4 | groups=4                                      : || [C.4] CONTR_5   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [C.4] FLOOR     ||
# ||   + - [ C.5: [MIN/REQ] [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - + || [MIN/REQ] C.5   ||
# ||   : For Everyday Builders: Confirms every workbench command forwards cleanly from repository root with four clear  : || [C.5] HUMAN     ||
# ||   :   safety exits and a verified ALGO-02 V2 Scripture witness sealing the root gateway shut.                      : || [C.5] HUMAN+    ||
# ||   : For Intermediate Developers: Keeps root `Makefile` strictly dry (`1` forwarding rule) while delegating live    : || [C.5] INTERMED  ||
# ||   :   readiness (`make makefile-ready`) and auditing (`make makefile-audit`) directly into `omnicode/Makefile`.    : || [C.5] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Hosts `makefile_closing.forwarder` delegated `[EXEC]` readiness port,    : || [C.5] ENGINE    ||
# ||   :   Double-Rail safe-stop variables, Proof Card binding, zero recipe duplication & V2 triadic witness sealing.   : || [C.5] ENGINE+   ||
# ||   : - witness_proceed  (+1:PROCEED)  : All verbs forward cleanly & `omnicheck make`/`fmt`/`seal` pass `2/2` (0).   : || [C.5] WIT_P1    ||
# ||   : - witness_await    (0:AWAIT)     : Root gateway rests cleanly at standby awaiting next workbench milestone.    : || [C.5] WIT_0     ||
# ||   : - witness_rollback (-1:ROLLBACK) : Delegated `make makefile-audit` catches tab, backslash, roster, or col skew.: || [C.5] WIT_N1    ||
# ||   : - witness_halt     (NULL:HALT)   : Duplicated root recipe, active Python, or broken hub/V2 seal locks gate.    : || [C.5] WIT_NULL  ||
# ||   : @scripture_third_key <Book Chapter:Verse> (<open:WEB|close:KJV>) [<THIRD_COORD>]                               : || [C.5] 3RD_KEY   ||
# ||   :   "<Exact Track 3 .txt verse text of derived 3rd key witness>"                                                 : || [C.5] 3RD_TXT   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [C.5] FLOOR     ||
# +=======================================================================================================================+===================+
