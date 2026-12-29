# +=======================================================================================================================+===================+
# || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Class B CMake Module (`*.cmake`) | [Z:+1] THRESHOLD || [Z:+1] OPENING  ||
# || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Pins+T4 | O.4 Parent Seam | O.5 Model | O.6 Gate      || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ O.0: Opening Index & Class B CMake Module Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-------------+ || [MIN/REQ] O.0   ||
# || | - [class]  cmake_opening.module : Reusable `.cmake` leaf (`include_guard(GLOBAL)` only; forbids `project()`).    | || [O.0] HOST_CLS  ||
# || | - [ladder] 4-Level Schema: Block -> Section (O.x) -> Subsection (O.x.y) -> Group (- - [ Group O.x.y.a ]).        | || [O.0] HIERARCHY ||
# || | - [O.1]    [MIN/REQ] Guard & Lower Floors  : `include_guard(GLOBAL)` + lower-floor `include(...)` (`rank < K`).  | || [O.0] ITEM_1    ||
# || | - [O.2]    [STD]     Module Firewall       : Zero FetchContent, zero Python, and zero `project()` overrides.     | || [O.0] ITEM_2    ||
# || | - [O.3]    [MIN/REQ] Strict Wall & T4 Pins : Defines `-Werror` wall + canonical `+1/0/-1/NULL` T4 axiom tokens.  | || [O.0] ITEM_3    ||
# || | - [O.4]    [OPT/EXT] Upstream Baton Seam   : Snapshots caller `${CMAKE_CURRENT_SOURCE_DIR}` & lower `_READY`.    | || [O.0] ITEM_4    ||
# || | - [O.5..6] [STD]     Tri-Aud Model & Gate  : Everyday + Intermediate + Senior/CPI-SI model & `@intake_posture`.  | || [O.0] ITEM_5    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
# || +---[ O.1: [MIN/REQ] Global Idempotent Include Guard (Zero `project()`) | Z=0 THRESHOLD ]--------------------------+ || [MIN/REQ] O.1   ||
# || | DOC: WHAT - Locks single-inclusion semantics (`include_guard(GLOBAL)`) across multi-include DAG wiring.          | || [O.1] DOC_WHAT  ||
# || | DOC: WHY  - Zero-orphan Block 2 folding ensures repeated `include(...)` stays harmless while root owns project().| || [O.1] DOC_WHY   ||
# || | DOC: HOW  - Floor 0 stands at `include_guard(GLOBAL)`; Floors 1..3 add `include(toolchain)` below it.            | || [O.1] DOC_HOW   ||
# || | ---[ O.1.1: Global Include Guard & Lower-Floor Mounts ]--------------------------------------------------------- | || [O.1.1] GUARD   ||
# || | - - [ Group O.1.1.a: Idempotent Global Guard ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
include_guard(GLOBAL)                                                                                                 # | || [O.1] INC_GUARD ||
# || | NOTE (Floors 1..3): `include(toolchain)` (and any strictly lower Floor `< rank`) right below `include_guard`.    | || [O.1] FLOOR_INC ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
# || +---[ O.2: [STD] Zero-Dep Offline, Zero-Python & No-Project Firewall | Z=0 FIREWALL ]------------------------------+ || [STD] O.2 WALL  ||
# || | DOC: WHAT - Enforces passive zero-fetch module discipline without resetting parent Track toolchain caches.       | || [O.2] DOC_WHAT  ||
# || | DOC: WHY  - Reusable `.cmake` modules must compose cleanly under any Track orchestrator with zero side effects.  | || [O.2] DOC_WHY   ||
# || | DOC: HOW  - Explicit read-only constants cross-checked against `@intake_posture` (`python=false`).               | || [O.2] DOC_HOW   ||
# || | ---[ O.2.1: Offline & Zero-Python Module Policy ]--------------------------------------------------------------- | || [O.2.1] WALL    ||
# || | - - [ Group O.2.1.a: No-Python & No-Fetch Booleans ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
set(OMNI_TEMPLATE_MOD_PYTHON_ALLOWED FALSE)                                                                           # | || [O.2] NO_PYTHON ||
set(OMNI_TEMPLATE_MOD_ALLOW_FETCH FALSE)                                                                              # | || [O.2] NO_FETCH  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
# || +---[ O.3: [MIN/REQ] Strict Warning Wall & Canonical T4 Axiom Tokens | Z=0 STRICT_WALL ]---------------------------+ || [MIN/REQ] O.3   ||
# || | DOC: WHAT - Pins baseline `-Werror`/`/WX` flags (`OMNI_BASE_STRICT_FLAGS`) and canonical T4 `+1/0/-1/NULL` tokens| || [O.3] DOC_WHAT  ||
# || | DOC: WHY  - Floor 0 owns strict flags & T4 axioms once; `NOT DEFINED` guards let Floors 1..3 inherit cleanly.    | || [O.3] DOC_WHY   ||
# || | DOC: HOW  - Standalone/Floor 0 sets `OMNI_BASE_STRICT_FLAGS` + `OMNI_T4_*`; Floors 1..3 reuse Floor 0 via `O.1`. | || [O.3] DOC_HOW   ||
# || | ---[ O.3.1: Strict Compiler Warning Flags & T4 Tokens ]--------------------------------------------------------- | || [O.3.1] PINS    ||
# || | - - [ Group O.3.1.a: Strict Warning Wall (MSVC / GCC / Clang) ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
# DOC: Strict compiler warning wall (-Wall -Wextra -Wpedantic -Werror / /W4 /WX).                                     # | || [O.3] DOC_WX1   ||
#   Invariants: Floor 0 owns baseline flags once; higher floors inherit cleanly via NOT DEFINED.                      # | || [O.3] DOC_WX2   ||
#   DAR: [E-LANG-0501 | Rollback] on missing guard/project leak; [E-LANG-0502] on unset wall.                         # | || [O.3] DOC_WX3   ||
if(NOT DEFINED OMNI_BASE_STRICT_FLAGS)                                                                                # | || [O.3] IF_FLAGS  ||
    if(MSVC)                                                                                                          # | || [O.3] IF_MSVC   ||
        set(OMNI_BASE_STRICT_FLAGS /W4 /WX)                                                                           # | || [O.3] MSVC_WX   ||
    else()                                                                                                            # | || [O.3] ELSE_UNIX ||
        set(OMNI_BASE_STRICT_FLAGS -Wall -Wextra -Wpedantic -Werror)                                                  # | || [O.3] GCC_WX    ||
    endif()                                                                                                           # | || [O.3] ENDIF_WX  ||
    set(OMNI_BEDROCK_STRICT_FLAGS ${OMNI_BASE_STRICT_FLAGS})                                                          # | || [O.3] COMPAT_WX ||
endif()                                                                                                               # | || [O.3] END_FLGS  ||
# || | - - [ Group O.3.1.b: Canonical T4 Quad-State Axiom Tokens ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.b   ||
if(NOT DEFINED OMNI_T4_PROCEED)                                                                                       # | || [O.3] IF_T4     ||
    set(OMNI_T4_CLEAR "+1:CLEAR")                                                                                     # | || [O.3] T4_CLR    ||
    set(OMNI_T4_CATCH "0:CATCH")                                                                                      # | || [O.3] T4_CAT    ||
    set(OMNI_T4_THROW "-1:THROW")                                                                                     # | || [O.3] T4_THW    ||
    set(OMNI_T4_TRIPWIRE "NULL:TRIPWIRE")                                                                             # | || [O.3] T4_TRP    ||
    set(OMNI_T4_PROCEED "+1:PROCEED")                                                                                 # | || [O.3] T4_PRD    ||
    set(OMNI_T4_AWAIT "0:AWAIT")                                                                                      # | || [O.3] T4_AWT    ||
    set(OMNI_T4_ROLLBACK "-1:ROLLBACK")                                                                               # | || [O.3] T4_RLB    ||
    set(OMNI_T4_HALT "NULL:HALT")                                                                                     # | || [O.3] T4_HLT    ||
endif()                                                                                                               # | || [O.3] END_T4    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
# || +---[ O.4: [OPT/EXT] Upstream Floor Baton Snapshot & Colon-Free Source Seam | Z=0 SEAM ]---------------------------+ || [OPT/EXT] O.4   ||
# || | DOC: WHAT - Captures caller root + upstream Floor baton while keeping elastic tool degradation distinct from 0.  | || [O.4] DOC_WHAT  ||
# || | DOC: WHY  - Keeps `target/.aliases/` symlinks intact & splits elastic `MIN` host tools from unproven `0:CATCH`.  | || [O.4] DOC_WHY   ||
# || | DOC: HOW  - Snapshots `_mod_upstream_ready`/`_state` at intake (`toolchain` absent implies Floor 0 self-mode).   | || [O.4] DOC_HOW   ||
# || | ---[ O.4.1: Upstream Floor Baton Snapshot & Caller Source Seam ]------------------------------------------------ | || [O.4.1] SEAM    ||
# || | - - [ Group O.4.1.a: Source Root & Upstream Baton Latch ] - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
set(OMNI_TEMPLATE_MOD_SOURCE_ROOT "${CMAKE_CURRENT_SOURCE_DIR}")                                                      # | || [O.4] SRC_ROOT  ||
set(_mod_upstream_ready "${OMNI_CMAKE_TOOLCHAIN_READY}")                                                              # | || [O.4] UP_READY  ||
set(_mod_upstream_state "${OMNI_CMAKE_TOOLCHAIN_CLOSING_STATE}")                                                      # | || [O.4] UP_STATE  ||
set(OMNI_TEMPLATE_MOD_ACCEL_MODE "ELASTIC:host_tools_optional")                                                       # | || [O.4] ACCEL_MD  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
# ||   + - [ O.5: [STD] Tri-Audience System Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - + || [STD] O.5 MODEL ||
# ||   : For Everyday Builders: Locks safety walls, four-state outcome tokens, and caller paths upfront so any Track    : || [O.5] HUMAN     ||
# ||   :   includes this module safely without breaking caches or guessing error states.                                : || [O.5] HUMAN+    ||
# ||   : For Intermediate Developers: Pairs `[MIN/REQ]` `include_guard(GLOBAL)` + strict flags with `[OPT/EXT]` earned  : || [O.5] INTERMED  ||
# ||   :   upstream baton snapshots (`_mod_upstream_ready`) so modules climb monotonically without circular includes.   : || [O.5] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Keeps `include_guard(GLOBAL)`, strict `-Werror` pins, T4 axiom tokens &  : || [O.5] ENGINE    ||
# ||   :   caller paths in Static Hemisphere X under `cmake_opening.module` ahead of Triple-Rail Block 3..5 execution.  : || [O.5] ENGINE+   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [O.5] FLOOR     ||
# ||   + - [ O.6: [MIN/REQ] Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - + || [MIN/REQ] O.6   ||
# ||   : @intake_posture class=cmake_opening.module | wx_safe=true | zero_deps=true | strict_warnings=true              : || [O.6] PROMISE   ||
# ||   : @intake_posture+ python=false | read_only=true | width_ceiling=143 | record_bytes=144 | no_leak=true           : || [O.6] PROMISE+  ||
# ||   : @intake_posture+ audience=tri | schema_tier=template_schema | subsections=4 | groups=5                         : || [O.6] PROMISE++ ||
# ||   : Equilibrium Confirmed: Include guard, strict warning wall, T4 axioms & source seam locked before Block 3.      : || [O.6] READY     ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [O.6] FLOOR     ||
# +=======================================================================================================================+===================+
