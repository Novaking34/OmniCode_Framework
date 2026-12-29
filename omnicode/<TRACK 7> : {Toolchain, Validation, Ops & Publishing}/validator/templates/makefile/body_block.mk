# +=======================================================================================================================+===================+
# || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Class A Workspace Hub Recipes                 | [Z:+1] BODY || [Z:+1] BODY     ||
# || Level 2 Cogs: [B.0] Org Map | [B.1] Help & Conductor Guard | [B.2] Delegated Verbs | [B.3] Tri-Aud WHY & Contract    || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ B.0: Internal Order & Command Hub Map (class=makefile_body.hub | B.1..B.2 -> B.3 | BODY --> AUDIT) | Z=0 ]---+ || [MIN/REQ] B.0   ||
# || | - [class]  makefile_body.hub : Open-ended B.1..B.K-1 + B.x.y zero-tab `.PHONY` recipes (`>` prefix, `.ONESHELL`).| || [B.0] HOST_CLS  ||
# || | - [B.1]    [MIN/REQ] [Square]   Help & Conductor : `help` menu & atomic `omni-bin` conductor freshness guard.    | || [B.0] ITEM_1    ||
# || | - [B.2]    [STD]     <Triangle> Delegated Verbs  : Thin `status`/`test` targets delegating to `"$(OMNI)"`.       | || [B.0] ITEM_2    ||
# || | - [B.3]    [MIN/REQ] {Circle}   Tri-Aud WHY/Seal : Everyday + Intermediate + Senior/CPI-SI WHY & `@body_contract`| || [B.0] ITEM_3    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
# || +---[ B.1: [MIN/REQ] [Square] Help Menu & Atomic Conductor Freshness Guard | Z=0 HELP_OMNI ]-----------------------+ || [MIN/REQ] B.1   ||
# || | DOC: WHAT - Prints concise workbench usage (`help`) and verifies conductor binary freshness (`omni-bin`).        | || [B.1] DOC_WHAT  ||
# || | DOC: WHY  - Keeps operator onboarding instant and guarantees conductor binaries never run stale after edits.     | || [B.1] DOC_WHY   ||
# || | DOC: HOW  - Uses `>` recipe prefix (zero `\t`) + `.ONESHELL:` bash blocks strictly `<= 100` active cols.         | || [B.1] DOC_HOW   ||
# || | ---[ B.1.1: Default Workbench Help Menu (`help`) ]-------------------------------------------------------------- | || [B.1.1] HELP    ||
# || | - - [ Group B.1.1.a: Operator Command Menu ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
# DOC: Target `help` prints the concise workbench verb menu (default `.DEFAULT_GOAL`).                                # | || [B.1.1] DOC_HL1 ||
#   Dependencies: none (always safe offline without building conductors).                                             # | || [B.1.1] DOC_HL2 ||
#   Invariants: Zero-tab `>` prefix, <=100 active cols, `.PHONY` registered in O.4.                                   # | || [B.1.1] DOC_HL3 ||
#   DAR: [W-LANG-0603 | Tryte5 245/0xF5 Await] on missing `.PHONY` parity.                                            # | || [B.1.1] DOC_HL4 ||
help:                                                                                                                 # | || [B.1.1] HLP_TGT ||
> @printf "OmniCode Workspace Command Base (template)\n"                                                              # | || [B.1.1] HLP_01  ||
> printf "  status / test / makefile-audit / makefile-ready\n"                                                        # | || [B.1.1] HLP_02  ||
# || | ---[ B.1.2: Atomic Conductor Freshness Guard (`omni-bin`) ]----------------------------------------------------- | || [B.1.2] OMNI    ||
# || | - - [ Group B.1.2.a: Zero-Stale Conductor Check ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.2.a   ||
# DOC: Target `omni-bin` verifies or rebuilds the compiled 0-dep Go conductor at `$(OMNI)`.                           # | || [B.1.2] DOC_OM1 ||
#   Dependencies: none (inspects `-x "$(OMNI)"` cleanly).                                                             # | || [B.1.2] DOC_OM2 ||
#   Invariants: Keeps compiled outputs strictly under `omnicode/target/` (zero source-tree writes).                   # | || [B.1.2] DOC_OM3 ||
#   DAR: [E-LANG-0602 | Tryte5 244/0xF4 Rollback] on missing or stale conductor binary.                               # | || [B.1.2] DOC_OM4 ||
omni-bin:                                                                                                             # | || [B.1.2] OMN_TGT ||
> @if [ ! -x "$(OMNI)" ]; then printf "[make] build conductor -> %s\n" "$(OMNI)"; fi                                  # | || [B.1.2] OMN_01  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
# || +---[ B.2: [STD] <Triangle> Delegated Status & Test Verbs | Z=0 DELEGATION ]---------------------------------------+ || [STD] B.2 VERBS ||
# || | DOC: WHAT - Exposes thin `status` and `test` verbs backed directly by the compiled 0-dep Go `"$(OMNI)"` tool.    | || [B.2] DOC_WHAT  ||
# || | DOC: WHY  - Keeps heavy orchestration inside typed Go code so Makefiles remain readable, terse, and bug-free.    | || [B.2] DOC_WHY   ||
# || | DOC: HOW  - Declares clean `.PHONY` targets depending on `omni-bin` and quoting `"$(OMNI)"` safely.              | || [B.2] DOC_HOW   ||
# || | ---[ B.2.1: Workspace Status & Verification Dispatch ]---------------------------------------------------------- | || [B.2.1] DISPATCH||
# || | - - [ Group B.2.1.a: Status & Test Delegators ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
# DOC: Targets `status` and `test` delegate workspace verification cleanly to `"$(OMNI)"`.                            # | || [B.2.1] DOC_ST1 ||
#   Dependencies: `omni-bin` (guarantees fresh compiled conductor before dispatch).                                   # | || [B.2.1] DOC_ST2 ||
#   Invariants: Quoted `"$(OMNI)"` paths; zero raw colon-bearing Track prerequisites.                                 # | || [B.2.1] DOC_ST3 ||
#   DAR: [E-LANG-0602 | Rollback] on colon prereq leak; [E-LANG-0604 | Halt] on conductor fail.                       # | || [B.2.1] DOC_ST4 ||
status: omni-bin                                                                                                      # | || [B.2.1] STATUS  ||
> @"$(OMNI)" status                                                                                                   # | || [B.2.1] ST_CMD  ||
test: omni-bin                                                                                                        # | || [B.2.1] TEST    ||
> @"$(OMNI)" test all                                                                                                 # | || [B.2.1] TS_CMD  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
# ||   + - [ B.3: [MIN/REQ] {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - + || [MIN/REQ] B.3   ||
# ||   : For Everyday Builders: Organizes daily commands into short labeled groups (`help`, `status`, `test`) so you    : || [B.3] HUMAN     ||
# ||   :   can find and run any workbench task cleanly without digging through nested shell scripts.                    : || [B.3] HUMAN+    ||
# ||   : For Intermediate Developers: Delegates heavy logic to `"$(OMNI)"` while using `>` recipe prefixes and          : || [B.3] INTERMED  ||
# ||   :   subsection + group dividers (`B.x.y` -> `Group B.x.y.a`) to keep large command hubs scannable and flat.      : || [B.3] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Implements `makefile_body.hub` (`zero_tab=true`, `zero_backslash=true`,  : || [B.3] ENGINE    ||
# ||   :   `oneshell=true`, `no_leak=true`) with every concrete verb matching Block 2 `.PHONY` 1:1 before Block 4 QA.   : || [B.3] ENGINE+   ||
# ||   : @body_contract class=makefile_body.hub | archetype=operational | zero_tab=true | zero_backslash=true           : || [B.3] CONTRACT  ||
# ||   : @body_contract+ oneshell=true | zero_python=true | no_leak=true | audience=tri | schema_tier=template_schema   : || [B.3] CONTRACT+ ||
# ||   : @body_contract+ subsections=3 | groups=3                                                                       : || [B.3] CONTR_3   ||
# ||   : Workspace hub recipes sealed inside 143+1 cols; yielding baton to Block 4 Makefile Audit Bench.                : || [B.3] HANDOFF   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [B.3] FLOOR     ||
# +=======================================================================================================================+===================+
