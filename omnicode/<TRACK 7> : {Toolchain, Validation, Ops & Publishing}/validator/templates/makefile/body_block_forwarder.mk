# +=======================================================================================================================+===================+
# || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Class B Thin Root Delegation                  | [Z:+1] BODY || [Z:+1] BODY     ||
# || Level 2 Cogs: [B.0] Org Map | [B.1] Single Forwarding Rule (B.1.1) | [B.2] Tri-Aud WHY & Body Contract               || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ B.0: Internal Order & Root Delegation Map (class=makefile_body.forwarder | B.1 -> B.2) | Z=0 NAVIGATION ]----+ || [MIN/REQ] B.0   ||
# || | - [class]  makefile_body.forwarder : Single-rule recursive delegation (`$(OMNI_TARGETS):` -> `omnicode/`).       | || [B.0] HOST_CLS  ||
# || | - [B.1]    [MIN/REQ] [Square] Single Forwarder : Dispatches every verb + knobs via `$(MAKE) --no-print-directory`| || [B.0] ITEM_1    ||
# || | - [B.2]    [MIN/REQ] {Circle} Tri-Aud WHY/Seal : Everyday + Intermediate + Senior/CPI-SI WHY & `@body_contract`. | || [B.0] ITEM_2    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
# || +---[ B.1: [MIN/REQ] [Square] Thin Single-Rule Forwarding Engine (`$(OMNI_TARGETS)`) | Z=0 FORWARDER ]-------------+ || [MIN/REQ] B.1   ||
# || | DOC: WHAT - Routes every verb in `$(OMNI_TARGETS)` straight to `omnicode/Makefile` passing `FLR` & `FORCE`.      | || [B.1] DOC_WHAT  ||
# || | DOC: WHY  - Maintains one single source of truth inside `omnicode/Makefile` with crisp `--no-print-directory`.   | || [B.1] DOC_WHY   ||
# || | DOC: HOW  - Uses `>` recipe prefix (zero tabs) to invoke recursive `$(MAKE) --no-print-directory -C omnicode`.   | || [B.1] DOC_HOW   ||
# || | ---[ B.1.1: Canonical Recursive Delegation Rule ]--------------------------------------------------------------- | || [B.1.1] RULE    ||
# || | - - [ Group B.1.1.a: Single Target-List Forwarder ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
# DOC: Single root target-list rule forwarding every `$(OMNI_TARGETS)` verb to `omnicode/`.                           # | || [B.1.1] DOC_FW1 ||
#   Dependencies: none (recursive `$(MAKE) --no-print-directory -C omnicode $@`).                                     # | || [B.1.1] DOC_FW2 ||
#   Invariants: Strictly 1 concrete rule; zero recipe duplication with `omnicode/Makefile`.                           # | || [B.1.1] DOC_FW3 ||
#   DAR: [E-LANG-0602 | Rollback] on duplicated recipe; [W-LANG-0603] on verb roster skew.                            # | || [B.1.1] DOC_FW4 ||
$(OMNI_TARGETS):                                                                                                      # | || [B.1.1] FWD_TGT ||
> @$(MAKE) --no-print-directory -C omnicode $@ FLR="$(FLR)" FORCE="$(FORCE)"                                          # | || [B.1.1] FWD_CMD ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
# ||   + - [ B.2: [MIN/REQ] {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - + || [MIN/REQ] B.2   ||
# ||   : For Everyday Builders: One tiny forwarding rule lets you run `make status`, `make test`, or `make makefile-    : || [B.2] HUMAN     ||
# ||   :   audit` straight from repository root with zero directory switching or remembered sub-paths.                  : || [B.2] HUMAN+    ||
# ||   : For Intermediate Developers: Delegates every `$(OMNI_TARGETS)` verb through one pattern-free `.PHONY` rule so  : || [B.2] INTERMED  ||
# ||   :   root and hub Makefiles never drift out of sync and sibling repositories stay completely independent.         : || [B.2] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Enforces `makefile_body.forwarder` (`rules=1`, `zero_duplication=true`,  : || [B.2] ENGINE    ||
# ||   :   `zero_tab=true`, `zero_backslash=true`, `no_leak=true`) audited by `omnicheck make` ahead of Block 4 QA.     : || [B.2] ENGINE+   ||
# ||   : @body_contract class=makefile_body.forwarder | archetype=operational | rules=1 | zero_duplication=true         : || [B.2] CONTRACT  ||
# ||   : @body_contract+ zero_tab=true | zero_backslash=true | zero_python=true | no_leak=true | audience=tri           : || [B.2] CONTRACT+ ||
# ||   : @body_contract+ schema_tier=template_schema | subsections=1 | groups=1                                         : || [B.2] CONTR_3   ||
# ||   : Root forwarding rule sealed inside 143+1 cols; yielding baton cleanly to Block 4 Delegated Audit Bench.        : || [B.2] HANDOFF   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [B.2] FLOOR     ||
# +=======================================================================================================================+===================+
