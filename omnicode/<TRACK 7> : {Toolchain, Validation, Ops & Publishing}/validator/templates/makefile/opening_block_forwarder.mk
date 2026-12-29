# +=======================================================================================================================+===================+
# || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Class B Root Forwarder Threshold | [Z:+1] THRESHOLD || [Z:+1] OPENING  ||
# || Level 2 Chambers: [O.0] Index | O.1 Shell+Prefix | O.2 Firewall | O.3 Target Roster | O.4 Phony | O.5..O.6 Gate      || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ O.0: Opening Index & Class B Root Forwarder Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-----------+ || [MIN/REQ] O.0   ||
# || | - [class]  makefile_opening.forwarder : Thin root forwarder (`Makefile` -> `omnicode/Makefile`; zero duplication)| || [O.0] HOST_CLS  ||
# || | - [ladder] 4-Level Schema: Block -> Section (O.x) -> Subsection (O.x.y) -> Group (- - [ Group O.x.y.a ]).        | || [O.0] HIERARCHY ||
# || | - [O.1]    [MIN/REQ] Shell+Prefix  : Locks `/bin/bash`, `-eu -o pipefail -c`, `.ONESHELL:` & `.RECIPEPREFIX := >`| || [O.0] ITEM_1    ||
# || | - [O.2]    [STD]     Firewall      : Locks zero-Python, zero-Fetch, zero-duplication & `FLR`/`FORCE` defaults.   | || [O.0] ITEM_2    ||
# || | - [O.3]    [MIN/REQ] Target Roster : Builds `OMNI_TARGETS` across flat `$(eval ...)` lines (zero `\` splits).    | || [O.0] ITEM_3    ||
# || | - [O.4]    [MIN/REQ] Phony Lock    : Single `.PHONY: $(OMNI_TARGETS)` shielding every forwarded verb at root.    | || [O.0] ITEM_4    ||
# || | - [O.5..6] [STD]     Tri-Aud/Gate  : Everyday + Intermediate + Senior/CPI-SI model & `@intake_posture`.          | || [O.0] ITEM_5    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
# || +---[ O.1: [MIN/REQ] Shell Discipline, `.ONESHELL:` & Zero-Tab `.RECIPEPREFIX := >` | Z=0 THRESHOLD ]--------------+ || [MIN/REQ] O.1   ||
# || | DOC: WHAT - Locks strict bash shell, single-shell recipes, `>` recipe prefix & default `help` goal via `eval`.   | || [O.1] DOC_WHAT  ||
# || | DOC: WHY  - Keeps root forwarder 100% tab-free and immune to trailing-space variable padding inside Option A.    | || [O.1] DOC_WHY   ||
# || | DOC: HOW  - Wraps every Make control directive in `$(eval ...)` ahead of `# | || [TAG] ||` right pillars.        | || [O.1] DOC_HOW   ||
# || | ---[ O.1.1: Strict Bash Shell & Zero-Tab Recipe Prefix ]-------------------------------------------------------- | || [O.1.1] SHELL   ||
# || | - - [ Group O.1.1.a: Shell, Goal, Recipe Prefix & Oneshell ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
$(eval SHELL := /bin/bash)                                                                                            # | || [O.1] SHELL     ||
$(eval .SHELLFLAGS := -eu -o pipefail -c)                                                                             # | || [O.1] SHFLAGS   ||
$(eval .DEFAULT_GOAL := help)                                                                                         # | || [O.1] DEF_GOAL  ||
$(eval .RECIPEPREFIX := >)                                                                                            # | || [O.1] RCP_PFX   ||
$(eval .ONESHELL:)                                                                                                    # | || [O.1] ONESHELL  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
# || +---[ O.2: [STD] Read-Only Forwarder Firewall & Operator Defaults | Z=0 FIREWALL ]---------------------------------+ || [STD] O.2 WALL  ||
# || | DOC: WHAT - Locks zero-Python, zero-Fetch, Option A `143`-col constants & overridable `FLR`/`FORCE` knobs.       | || [O.2] DOC_WHAT  ||
# || | DOC: WHY  - Ensures root invocations pass canonical defaults straight to `omnicode/Makefile` with zero drift.    | || [O.2] DOC_WHY   ||
# || | DOC: HOW  - Defines immutable `OMNI_ROOT_MK_*` policy constants and overridable knobs via `$(eval ...)`.         | || [O.2] DOC_HOW   ||
# || | ---[ O.2.1: Forwarder Policy Constants & Override Defaults ]---------------------------------------------------- | || [O.2.1] WALL    ||
# || | - - [ Group O.2.1.a: Passivity & Target Quota Pins ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
# DOC: Forwarder policy pins enforcing zero-Python, zero-Fetch & Option A 143-col hygiene.                            # | || [O.2] DOC_WL1   ||
#   Invariants: Evaluated via $(eval ...) so right-hand `# | ||` rails never pad values.                              # | || [O.2] DOC_WL2   ||
#   DAR: [E-LANG-0601 | Rollback] on tab/bslash; [E-LANG-0602] on duplicated root recipe.                             # | || [O.2] DOC_WL3   ||
$(eval OMNI_ROOT_MK_PYTHON_ALLOWED := false)                                                                          # | || [O.2] NO_PYTHON ||
$(eval OMNI_ROOT_MK_ALLOW_FETCH := false)                                                                             # | || [O.2] NO_FETCH  ||
$(eval OMNI_ROOT_MK_VAULT_COLS := 143)                                                                                # | || [O.2] VAULT_143 ||
$(eval OMNI_ROOT_MK_ACTIVE_MAX := 100)                                                                                # | || [O.2] ACT_100   ||
$(eval OMNI_ROOT_MK_EXPECTED_TARGETS := 6)                                                                            # | || [O.2] EXP_N     ||
# || | - - [ Group O.2.1.b: Operator Override Defaults (FLR / FORCE) ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.b   ||
$(eval FLR ?= floor6_orchestrator)                                                                                    # | || [O.2] FLR_DEF   ||
$(eval FORCE ?= 0)                                                                                                    # | || [O.2] FRC_DEF   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
# || +---[ O.3: [MIN/REQ] Forwarded Target Roster (`OMNI_TARGETS`, Zero `\`) | Z=0 ROSTER ]-----------------------------+ || [MIN/REQ] O.3   ||
# || | DOC: WHAT - Assembles `OMNI_TARGETS` across flat `$(eval ...)` lines matching `omnicode/Makefile` `.PHONY` 1:1.  | || [O.3] DOC_WHAT  ||
# || | DOC: WHY  - Eliminates backslash continuations while keeping every forwarded verb under `<= 100` active cols.    | || [O.3] DOC_WHY   ||
# || | DOC: HOW  - Uses `:=` on group 1 and `+=` on subsequent groups so `$(eval ...)` trims trailing rail spaces.      | || [O.3] DOC_HOW   ||
# || | ---[ O.3.1: Flat `OMNI_TARGETS` Accumulation Groups ]----------------------------------------------------------- | || [O.3.1] ROSTER  ||
# || | - - [ Group O.3.1.a: Core Workbench & Self-Audit Verbs ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
$(eval OMNI_TARGETS := help omni-bin status test)                                                                     # | || [O.3] GRP_1     ||
$(eval OMNI_TARGETS += makefile-audit makefile-ready)                                                                 # | || [O.3] GRP_2     ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
# || +---[ O.4: [MIN/REQ] Root `.PHONY` Protection Lock | Z=0 PHONY ]---------------------------------------------------+ || [MIN/REQ] O.4   ||
# || | DOC: WHAT - Marks all targets in `$(OMNI_TARGETS)` `.PHONY` so root files/folders never shadow forwarded verbs.  | || [O.4] DOC_WHAT  ||
# || | DOC: WHY  - Guarantees root `make status`, `make test` & `make makefile-audit` always forward cleanly into hub.  | || [O.4] DOC_WHY   ||
# || | DOC: HOW  - Declares single flat `.PHONY: $(OMNI_TARGETS)` line cleanly inside Option A `143`-col bounds.        | || [O.4] DOC_HOW   ||
# || | ---[ O.4.1: Single Aggregate `.PHONY` Lock ]-------------------------------------------------------------------- | || [O.4.1] PHONY   ||
# || | - - [ Group O.4.1.a: Phony Protection Across Forwarded Verbs ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
.PHONY: $(OMNI_TARGETS)                                                                                               # | || [O.4] PHONY_ALL ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
# ||   + - [ O.5: [STD] Tri-Audience System Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - + || [STD] O.5 MODEL ||
# ||   : For Everyday Builders: Lists every valid `make <verb>` you can type from repository root without needing to    : || [O.5] HUMAN     ||
# ||   :   `cd omnicode/` first, keeping sibling repositories cleanly isolated beside `omnicode/`.                      : || [O.5] HUMAN+    ||
# ||   : For Intermediate Developers: Builds `OMNI_TARGETS` with flat `$(eval ... += ...)` lines and one `.PHONY` lock  : || [O.5] INTERMED  ||
# ||   :   so Block 3 needs only a single recursive forwarding rule with zero duplicated recipes.                       : || [O.5] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Confines shell/prefix axioms, quota pins & `OMNI_TARGETS` inside Static  : || [O.5] ENGINE    ||
# ||   :   Hemisphere X under `makefile_opening.forwarder` audited 1:1 against hub `.PHONY` by `omnicheck make`.        : || [O.5] ENGINE+   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [O.5] FLOOR     ||
# ||   + - [ O.6: [MIN/REQ] Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - + || [MIN/REQ] O.6   ||
# ||   : @intake_posture class=makefile_opening.forwarder | zero_tab=true | zero_backslash=true | oneshell=true         : || [O.6] PROMISE   ||
# ||   : @intake_posture+ zero_duplication=true | python=false | width_ceiling=143 | record_bytes=144 | no_leak=true    : || [O.6] PROMISE+  ||
# ||   : @intake_posture+ audience=tri | schema_tier=template_schema | subsections=4 | groups=5                         : || [O.6] PROMISE++ ||
# ||   : Equilibrium Confirmed: Shell prefix, `OMNI_TARGETS` roster & `.PHONY` lock ready ahead of Block 3 forwarder.   : || [O.6] READY     ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [O.6] FLOOR     ||
# +=======================================================================================================================+===================+
