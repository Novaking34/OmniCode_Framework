# +=======================================================================================================================+===================+
# || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Class A Workspace Hub Threshold  | [Z:+1] THRESHOLD || [Z:+1] OPENING  ||
# || Level 2 Chambers: [O.0] Index | O.1 Shell+Prefix | O.2 Firewall | O.3 Paths+FLR | O.4 Phony | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ O.0: Opening Index & Class A Hub Threshold Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]------------+ || [MIN/REQ] O.0   ||
# || | - [class]  makefile_opening.hub : Canonical workspace hub (`omnicode/Makefile`; owns all concrete `.PHONY` jobs).| || [O.0] HOST_CLS  ||
# || | - [ladder] 4-Level Schema: Block -> Section (O.x) -> Subsection (O.x.y) -> Group (- - [ Group O.x.y.a ]).        | || [O.0] HIERARCHY ||
# || | - [O.1]    [MIN/REQ] Shell+Prefix : Locks `/bin/bash`, `-eu -o pipefail -c`, `.ONESHELL:` & `.RECIPEPREFIX := >`.| || [O.0] ITEM_1    ||
# || | - [O.2]    [STD]     Firewall     : Locks zero-Python, zero-Fetch, 143-col geometry & expected target count.     | || [O.0] ITEM_2    ||
# || | - [O.3]    [MIN/REQ] Paths+FLR    : Binds `OMNI`, colon-safe Track vars, Makefile twin paths & default `FLR`.    | || [O.0] ITEM_3    ||
# || | - [O.4]    [MIN/REQ] Phony Roster : Flat `.PHONY:` declarations (zero `\` splits) matching Block 3..5 1:1.       | || [O.0] ITEM_4    ||
# || | - [O.5..6] [STD]     Tri-Aud/Gate : Everyday + Intermediate + Senior/CPI-SI model & `@intake_posture`.           | || [O.0] ITEM_5    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
# || +---[ O.1: [MIN/REQ] Shell Discipline, `.ONESHELL:` & Zero-Tab `.RECIPEPREFIX := >` | Z=0 THRESHOLD ]--------------+ || [MIN/REQ] O.1   ||
# || | DOC: WHAT - Locks strict bash shell, single-shell recipes, `>` recipe prefix & default `help` goal via `eval`.   | || [O.1] DOC_WHAT  ||
# || | DOC: WHY  - Eliminates `\t` tabs, `\` continuations & trailing-space var bugs inside Option A `143`-col frames.  | || [O.1] DOC_WHY   ||
# || | DOC: HOW  - Wraps each assignment in `$(eval ...)` so trailing `# | || [TAG] ||` comments never pad values.      | || [O.1] DOC_HOW   ||
# || | ---[ O.1.1: Strict Bash Shell & Zero-Tab Recipe Prefix ]-------------------------------------------------------- | || [O.1.1] SHELL   ||
# || | - - [ Group O.1.1.a: Shell, Goal, Recipe Prefix & Oneshell ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
$(eval SHELL := /bin/bash)                                                                                            # | || [O.1] SHELL     ||
$(eval .SHELLFLAGS := -eu -o pipefail -c)                                                                             # | || [O.1] SHFLAGS   ||
$(eval .DEFAULT_GOAL := help)                                                                                         # | || [O.1] DEF_GOAL  ||
$(eval .RECIPEPREFIX := >)                                                                                            # | || [O.1] RCP_PFX   ||
$(eval .ONESHELL:)                                                                                                    # | || [O.1] ONESHELL  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
# || +---[ O.2: [STD] Zero-Dep Offline & Pure-ASCII Hygiene Firewall | Z=0 FIREWALL ]-----------------------------------+ || [STD] O.2 WALL  ||
# || | DOC: WHAT - Locks zero-Python, zero-Fetch, Option A `143`-col ceiling & expected target count upfront.           | || [O.2] DOC_WHAT  ||
# || | DOC: WHY  - Supplies Block 4 `makefile-audit` and Block 5 `makefile-ready` live single-source policy values.     | || [O.2] DOC_WHY   ||
# || | DOC: HOW  - Defines immutable `OMNI_MK_*` policy variables via `$(eval ...)` immune to right-rail whitespace.    | || [O.2] DOC_HOW   ||
# || | ---[ O.2.1: Offline Policy & Option A Frame Constants ]--------------------------------------------------------- | || [O.2.1] WALL    ||
# || | - - [ Group O.2.1.a: Passivity & Target Quota Pins ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
# DOC: Policy pins enforcing zero-Python, zero-Fetch & Option A 143-col GNU Make bounds.                              # | || [O.2] DOC_WL1   ||
#   Invariants: Evaluated via $(eval ...) so right-hand `# | ||` rails never inject trailing spaces.                  # | || [O.2] DOC_WL2   ||
#   DAR: [E-LANG-0601 | Rollback] on tab/bslash; [E-LANG-0602] on colon prereq or Python leak.                        # | || [O.2] DOC_WL3   ||
$(eval OMNI_MK_PYTHON_ALLOWED := false)                                                                               # | || [O.2] NO_PYTHON ||
$(eval OMNI_MK_ALLOW_FETCH := false)                                                                                  # | || [O.2] NO_FETCH  ||
$(eval OMNI_MK_VAULT_COLS := 143)                                                                                     # | || [O.2] VAULT_143 ||
$(eval OMNI_MK_ACTIVE_MAX := 100)                                                                                     # | || [O.2] ACT_100   ||
$(eval OMNI_MK_EXPECTED_TARGETS := 6)                                                                                 # | || [O.2] EXP_N     ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
# || +---[ O.3: [MIN/REQ] Canonical Workspace Paths & Default Overrides | Z=0 PATHS ]-----------------------------------+ || [MIN/REQ] O.3   ||
# || | DOC: WHAT - Binds conductor binary `OMNI`, paired Makefile paths & overridable `FLR`/`FORCE` knobs cleanly.      | || [O.3] DOC_WHAT  ||
# || | DOC: WHY  - Keeps colon-bearing Track dirs inside shell-quoted strings, never raw Make prerequisite lists.       | || [O.3] DOC_WHY   ||
# || | DOC: HOW  - Uses `$(eval ...)` with deferred `$$(...)` so `CURDIR` and `abspath` resolve cleanly with zero pad.  | || [O.3] DOC_HOW   ||
# || | ---[ O.3.1: Conductor Binary, Paired Makefiles & Knobs ]-------------------------------------------------------- | || [O.3.1] PATHS   ||
# || | - - [ Group O.3.1.a: Conductor & Twin File Anchors ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
$(eval OMNI := $$(CURDIR)/target/release/omni)                                                                        # | || [O.3] OMNI_BIN  ||
$(eval HUB_MK := $$(CURDIR)/Makefile)                                                                                 # | || [O.3] HUB_MK    ||
$(eval REPO_ROOT := $$(abspath $$(CURDIR)/..))                                                                        # | || [O.3] REPO_RT   ||
$(eval ROOT_MK := $$(REPO_ROOT)/Makefile)                                                                             # | || [O.3] ROOT_MK   ||
# || | - - [ Group O.3.1.b: Operator Override Defaults (FLR / FORCE) ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.b   ||
$(eval FLR ?= floor6_orchestrator)                                                                                    # | || [O.3] FLR_DEF   ||
$(eval FORCE ?= 0)                                                                                                    # | || [O.3] FRC_DEF   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
# || +---[ O.4: [MIN/REQ] Flat `.PHONY` Target Roster (Zero `\`) | Z=0 PHONY ]------------------------------------------+ || [MIN/REQ] O.4   ||
# || | DOC: WHAT - Registers every workbench target as `.PHONY` across flat single-line declarations (zero `\`).        | || [O.4] DOC_WHAT  ||
# || | DOC: WHY  - Prevents root files/folders from shadowing Make verbs and enforces 1:1 `.PHONY` <-> recipe parity.   | || [O.4] DOC_WHY   ||
# || | DOC: HOW  - Groups cumulative `.PHONY:` declarations by lane (`status`, `build`, `audit`, `ready`).              | || [O.4] DOC_HOW   ||
# || | ---[ O.4.1: Cumulative Single-Line `.PHONY` Declarations ]------------------------------------------------------ | || [O.4.1] PHONY   ||
# || | - - [ Group O.4.1.a: Core Workbench & Self-Audit Verbs ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
.PHONY: help omni-bin status test                                                                                     # | || [O.4] PHONY_1   ||
.PHONY: makefile-audit makefile-ready                                                                                 # | || [O.4] PHONY_2   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
# ||   + - [ O.5: [STD] Tri-Audience System Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - + || [STD] O.5 MODEL ||
# ||   : For Everyday Builders: Locks safe shell stops, default floor settings, and short verb names up front so        : || [O.5] HUMAN     ||
# ||   :   typing `make <verb>` runs predictably without accidental file collisions or hidden environment state.        : || [O.5] HUMAN+    ||
# ||   : For Intermediate Developers: Uses `$(eval .RECIPEPREFIX := >)`, `.ONESHELL:` and flat `.PHONY:` lines so you   : || [O.5] INTERMED  ||
# ||   :   never battle invisible tabs, trailing-space variable bugs, or backslash line-continuation hazards.           : || [O.5] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Confines shell/prefix axioms, firewall pins & `.PHONY` roster inside     : || [O.5] ENGINE    ||
# ||   :   Static Hemisphere X under `makefile_opening.hub` audited 1:1 by `omnicheck make` & `auditors/opening.rs`.    : || [O.5] ENGINE+   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [O.5] FLOOR     ||
# ||   + - [ O.6: [MIN/REQ] Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - + || [MIN/REQ] O.6   ||
# ||   : @intake_posture class=makefile_opening.hub | zero_tab=true | zero_backslash=true | oneshell=true               : || [O.6] PROMISE   ||
# ||   : @intake_posture+ python=false | width_ceiling=143 | record_bytes=144 | no_leak=true                            : || [O.6] PROMISE+  ||
# ||   : @intake_posture+ audience=tri | schema_tier=template_schema | subsections=4 | groups=5                         : || [O.6] PROMISE++ ||
# ||   : Equilibrium Confirmed: Shell discipline, paths & `.PHONY` roster locked cleanly before Block 3 recipes begin.  : || [O.6] READY     ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [O.6] FLOOR     ||
# +=======================================================================================================================+===================+
