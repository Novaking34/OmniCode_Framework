# +=======================================================================================================================+===================+
# || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Class B CMake Module (`*.cmake`) | [Z:+1] THRESHOLD || [Z:+1] OPENING  ||
# || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Pins+T4 | O.4 Parent Seam | O.5 Model | O.6 Gate      || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ O.0: Opening Index & Class B CMake Module Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-------------+ || [REQ] O.0 INDEX ||
# || | - [class]  cmake_module : Reusable `.cmake` leaf (`include_guard(GLOBAL)` only; forbids `project()` calls).      | || [O.0] HOST_CLS  ||
# || | - [O.1]    [REQ] Guard & Lower Floors  : `include_guard(GLOBAL)` + lower-floor `include(...)` for Floors 1..3.   | || [O.0] ITEM_1    ||
# || | - [O.2]    Module Isolation Firewall   : Zero FetchContent, zero Python, and zero `project()` overrides.         | || [O.0] ITEM_2    ||
# || | - [O.3]    [REQ] Strict Wall & T4 Pins : Defines `-Werror` wall + canonical `+1/0/-1/NULL` T4 axiom tokens.      | || [O.0] ITEM_3    ||
# || | - [O.4]    Parent Orchestrator Seam    : Reads caller `${CMAKE_CURRENT_SOURCE_DIR}` cleanly across symlinks.     | || [O.0] ITEM_4    ||
# || | - [O.5..6] Dual-Audience Model & Gate  : `Data == Code == Docs` projection + `@intake_posture` (`cmake_module`). | || [O.0] ITEM_5    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
# || +---[ O.1: Global Idempotent Include Guard (Zero `project()`) | Z=0 THRESHOLD ]------------------------------------+ || [REQ] O.1 GUARD ||
# || | DOC: WHAT - Locks single-inclusion semantics (`include_guard(GLOBAL)`) across multi-include DAG wiring.          | || [O.1] DOC_WHAT  ||
# || | DOC: WHY  - Zero-orphan Block 2 folding ensures repeated `include(...)` stays harmless while root owns project().| || [O.1] DOC_WHY   ||
# || | DOC: HOW  - Floor 0 stands at `include_guard(GLOBAL)`; Floors 1..3 add `include(toolchain)` below it.            | || [O.1] DOC_HOW   ||
include_guard(GLOBAL)                                                                                                 # | || [O.1] INC_GUARD ||
# || | NOTE (Floors 1..3): `include(toolchain)` (and any strictly lower Floor `< rank`) right below `include_guard`.    | || [O.1] FLOOR_INC ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
# || +---[ O.2: Zero-Dep Offline, Zero-Python & No-Project Firewall | Z=0 FIREWALL ]------------------------------------+ || [O.2] FIREWALL  ||
# || | DOC: WHAT - Enforces passive zero-fetch module discipline without resetting parent Track toolchain caches.       | || [O.2] DOC_WHAT  ||
# || | DOC: WHY  - Reusable `.cmake` modules must compose cleanly under any Track orchestrator with zero side effects.  | || [O.2] DOC_WHY   ||
# || | DOC: HOW  - Explicit read-only constants cross-checked against `@intake_posture` (`python=false`).               | || [O.2] DOC_HOW   ||
set(OMNI_TEMPLATE_MOD_PYTHON_ALLOWED FALSE)                                                                           # | || [O.2] NO_PYTHON ||
set(OMNI_TEMPLATE_MOD_ALLOW_FETCH FALSE)                                                                              # | || [O.2] NO_FETCH  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
# || +---[ O.3: Strict Warning Wall & Canonical T4 Axiom Tokens | Z=0 STRICT_WALL ]-------------------------------------+ || [REQ] O.3 WALL  ||
# || | DOC: WHAT - Pins baseline `-Werror`/`/WX` flags (`OMNI_BASE_STRICT_FLAGS`) and canonical T4 `+1/0/-1/NULL` tokens| || [O.3] DOC_WHAT  ||
# || | DOC: WHY  - Floor 0 owns strict flags & T4 axioms once; `NOT DEFINED` guards let Floors 1..3 inherit cleanly.    | || [O.3] DOC_WHY   ||
# || | DOC: HOW  - Standalone/Floor 0 sets `OMNI_BASE_STRICT_FLAGS` + `OMNI_T4_*`; Floors 1..3 reuse Floor 0 via `O.1`. | || [O.3] DOC_HOW   ||
if(NOT DEFINED OMNI_BASE_STRICT_FLAGS)                                                                                # | || [O.3] IF_FLAGS  ||
    if(MSVC)                                                                                                          # | || [O.3] IF_MSVC   ||
        set(OMNI_BASE_STRICT_FLAGS /W4 /WX)                                                                           # | || [O.3] MSVC_WX   ||
    else()                                                                                                            # | || [O.3] ELSE_UNIX ||
        set(OMNI_BASE_STRICT_FLAGS -Wall -Wextra -Wpedantic -Werror)                                                  # | || [O.3] GCC_WX    ||
    endif()                                                                                                           # | || [O.3] ENDIF_WX  ||
    set(OMNI_BEDROCK_STRICT_FLAGS ${OMNI_BASE_STRICT_FLAGS})                                                          # | || [O.3] COMPAT_WX ||
endif()                                                                                                               # | || [O.3] END_FLGS  ||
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
# || +---[ O.4: Upstream Floor Baton Snapshot & Colon-Free Source Seam | Z=0 SEAM ]-------------------------------------+ || [O.4] SEAM      ||
# || | DOC: WHAT - Captures caller root + upstream Floor baton while keeping elastic tool degradation distinct from 0.  | || [O.4] DOC_WHAT  ||
# || | DOC: WHY  - Keeps `target/.aliases/` symlinks intact & splits elastic `MIN` host tools from unproven `0:CATCH`.  | || [O.4] DOC_WHY   ||
# || | DOC: HOW  - Snapshots `_mod_upstream_ready`/`_state` at intake (`toolchain` absent implies Floor 0 self-mode).   | || [O.4] DOC_HOW   ||
set(OMNI_TEMPLATE_MOD_SOURCE_ROOT "${CMAKE_CURRENT_SOURCE_DIR}")                                                      # | || [O.4] SRC_ROOT  ||
set(_mod_upstream_ready "${OMNI_CMAKE_TOOLCHAIN_READY}")                                                              # | || [O.4] UP_READY  ||
set(_mod_upstream_state "${OMNI_CMAKE_TOOLCHAIN_CLOSING_STATE}")                                                      # | || [O.4] UP_STATE  ||
set(OMNI_TEMPLATE_MOD_ACCEL_MODE "ELASTIC:host_tools_optional")                                                       # | || [O.4] ACCEL_MD  ||
# || +------------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
# ||   + - [ O.5: Dual-Audience System Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - - - -+ || [O.5] Z=-1 BOX  ||
# ||   : For Everyday Builders: Locks safety walls, four-state outcome tokens, and caller paths upfront so any Track    : || [O.5] HUMAN     ||
# ||   :   includes this module safely without breaking caches or guessing error states.                                : || [O.5] HUMAN+    ||
# ||   : For Systems Programmers & Architects: Keeps `include_guard(GLOBAL)`, strict `-Werror` pins, T4 axiom tokens,   : || [O.5] ENGINE    ||
# ||   :   and caller-scoped paths in Static Hemisphere X cleanly ahead of Triple-Rail Block 3..5 execution.            : || [O.5] ENGINE+   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [O.5] FLOOR     ||
# ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [O.6] Z=-1 BOX  ||
# ||   : @intake_posture class=cmake_module | wx_safe=true | zero_deps=true | strict_warnings=true | python=false       : || [O.6] PROMISE   ||
# ||   : @intake_posture+ read_only=true | width_ceiling=143 | record_bytes=144 | no_leak=true                          : || [O.6] PROMISE+  ||
# ||   : Equilibrium Confirmed: Include guard, strict warning wall, T4 axioms & source seam locked before Block 3.      : || [O.6] READY     ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [O.6] FLOOR     ||
# +=======================================================================================================================+===================+
