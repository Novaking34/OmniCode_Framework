# +=======================================================================================================================+===================+
# || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | <CMAKE INTAKE & STRICT WALL>   | [Z:+1] THRESHOLD   || [Z:+1] OPENING  ||
# || Level 2 Chambers: O.1 Project | O.2 Firewall | O.3 Warnings | O.4 Interface | O.5 Slate | O.6 Model | O.7 Posture    || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# ||                                                                                                                      ||                 ||
# || +---[ O.1: Minimum CMake Floor, Project Identity & CTest Intake | Z=0 THRESHOLD ]----------------------------------+ || [O.1] PROJECT   ||
# ||   + - [ DOC: Clean-Room Project Anchor ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
# ||   : Everyday: Pins the minimum CMake tool version, project name, and built-in CTest runner right at line 1.        : ||                 ||
# ||   : Systems : Declares `cmake_minimum_required`, `project(... LANGUAGES C)`, and `include(CTest)` before Block 3.  : ||                 ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ ||                 ||
cmake_minimum_required(VERSION 3.20)                                                                                  # | || [O.1] CMAKE_MIN ||
project(                                                                                                              # | || [O.1] PROJ_BEG  ||
    omnicode_template                                                                                                 # | || [O.1] PROJ_NAME ||
    VERSION 0.1.3                                                                                                     # | || [O.1] VERSION   ||
    DESCRIPTION "OmniCode Option A CMake Template Build & CTest Reference"                                            # | || [O.1] DESC      ||
    LANGUAGES C                                                                                                       # | || [O.1] LANGS     ||
)                                                                                                                     # | || [O.1] PROJ_END  ||
include(CTest)                                                                                                        # | || [O.1] CTEST     ||
set(CMAKE_EXPORT_COMPILE_COMMANDS ON)                                                                                 # | || [O.1] COMPDB    ||
# || +------------------------------------------------------------------------------------------------------------------+ ||                 ||
# ||                                                                                                                      ||                 ||
# || +---[ O.2: Zero-Dep Offline & Zero-Shebang Firewall | Z=0 FIREWALL ]-----------------------------------------------+ || [O.2] FIREWALL  ||
# ||   + - [ DOC: Built-In CMake Tooling Without Network Downloads ] - - - - - - - - - - - - - - - - - - - - - - - - - -+ ||                 ||
# ||   : Everyday: Bans network package fetchers, scripts, and Python so builds finish cleanly offline.                 : ||                 ||
# ||   : Systems : Zero FetchContent/ExternalProject; builds rely solely on local CMake, Ninja, and system compilers.   : ||                 ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ ||                 ||
set(OMNI_TEMPLATE_PYTHON_ALLOWED FALSE)                                                                               # | || [O.2] NO_PYTHON ||
set(OMNI_TEMPLATE_ALLOW_FETCH FALSE)                                                                                  # | || [O.2] NO_FETCH  ||
# || +------------------------------------------------------------------------------------------------------------------+ ||                 ||
# ||                                                                                                                      ||                 ||
# || +---[ O.3: Strict Compiler Warning Wall (-Werror / /WX) | Z=0 STRICT WALL ]----------------------------------------+ || [REQ] O.3 WALL  ||
# ||   + - [ DOC: Zero-Warning Hardware Header Gate ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
# ||   : Everyday: Forces every compiler warning to halt the build immediately so subtle bugs never slip through.       : ||                 ||
# ||   : Systems : Defines `OMNI_BEDROCK_STRICT_FLAGS` bound tightly to `-Werror` (GNU/Clang) or `/WX` (MSVC).          : ||                 ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ ||                 ||
if(MSVC)                                                                                                              # | || [O.3] IF_MSVC   ||
    set(OMNI_BEDROCK_STRICT_FLAGS /W4 /WX)                                                                            # | || [O.3] MSVC_WX   ||
else()                                                                                                                # | || [O.3] ELSE_UNIX ||
    set(OMNI_BEDROCK_STRICT_FLAGS -Wall -Wextra -Wpedantic -Werror)                                                   # | || [O.3] GCC_WX    ||
endif()                                                                                                               # | || [O.3] ENDIF_WX  ||
# || +------------------------------------------------------------------------------------------------------------------+ ||                 ||
# ||                                                                                                                      ||                 ||
# || +---[ O.4: Interface Include Target & Public Header Roster | Z=0 INTERFACE ]---------------------------------------+ || [O.4] INTERFACE ||
# ||   + - [ DOC: Exposed Clean Include Boundary ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ ||                 ||
# ||   : Everyday: Shares the project's `include/` folder cleanly with test targets without pulling global flags.       : ||                 ||
# ||   : Systems : Exposes `omnicode_template` INTERFACE target and explicit empty/rostered `OMNI_TEMPLATE_PUBLIC_HDRS`.: ||                 ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ ||                 ||
add_library(omnicode_template INTERFACE)                                                                              # | || [O.4] ADD_LIB   ||
target_include_directories(                                                                                           # | || [O.4] INC_BEG   ||
    omnicode_template                                                                                                 # | || [O.4] INC_TGT   ||
    INTERFACE "${CMAKE_CURRENT_SOURCE_DIR}/include"                                                                   # | || [O.4] INC_DIR   ||
)                                                                                                                     # | || [O.4] INC_END   ||
set(OMNI_TEMPLATE_PUBLIC_HEADERS "")                                                                                  # | || [O.4] HDR_LIST  ||
# || +------------------------------------------------------------------------------------------------------------------+ ||                 ||
# ||                                                                                                                      ||                 ||
# || +---[ O.5: Companion cmake.slate 1:1 Pairing & Out-of-Source Ninja Law | Z=0 SLATE ]-------------------------------+ || [O.5] SLATE     ||
# || | - Pair `CMakeLists.txt` 1:1 with passive `cmake.slate` (header counts, ASM roster & probe matrix parity).        | || [O.5] PAIR_RULE ||
# || | - Always build out-of-source (`cmake -G Ninja -S . -B ../target/<dir>`) so `:` paths never corrupt Makefiles.    | || [O.5] NINJA_LAW ||
# || +------------------------------------------------------------------------------------------------------------------+ ||                 ||
# ||                                                                                                                      ||                 ||
# ||   + - [ O.6: Dual-Audience Mental Model | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
# ||   : For Everyday Builders: Sets compiler safety rules, header folder paths, and offline locks before Block 3       : || [O.6] HUMAN     ||
# ||   :   builds reusable probe functions and Block 4 runs automated tests.                                            : ||                 ||
# ||   : For Systems Programmers & Architects: Keeps `project()`, `CTest`, `-Werror` flags, and `INTERFACE` targets     : || [O.6] ENGINE    ||
# ||   :   inside Static X (Block 2) ahead of Block 3 pure `function(...)` cogs (`[PROTO] SYNTYNE`).                    : ||                 ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ ||                 ||
# ||                                                                                                                      ||                 ||
# ||   + - [ O.7: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [O.7] Z=-1 BOX  ||
# ||   : @intake_posture wx_safe=true | zero_deps=true | strict_warnings=true | python=false                            : || [O.7] PROMISE   ||
# ||   : Equilibrium Confirmed: CMake floor, strict warning wall, and interface library ready for Block 3 cogs.         : || [O.7] READY     ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ ||                 ||
# +=======================================================================================================================+===================+
