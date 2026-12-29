# +=======================================================================================================================+===================+
# || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Class B Staleness & Build Helpers            | [Z:+1] BODY  || [Z:+1] BODY     ||
# || Level 2 Cogs: [B.0] Org Map | [B.1] Staleness Probe | [B.2] Atomic Build | [B.3] Tri-Aud WHY & Contract              || [Z:0] BLUEPRINT ||
# +=======================================================================================================================+===================+
# || +---[ B.0: Internal Order & Runner Helper Map (class=shell_body.runner | B.1..B.2 -> B.3 | BODY --> AUDIT) ]-------+ || [MIN/REQ] B.0   ||
# || | - [class]  shell_body.runner : Staleness check (`find -newer`) + atomic `$BIN_PATH.tmp.$$` external cache build. | || [B.0] HOST_CLS  ||
# || | - [B.1]    [MIN/REQ] [Square]   Staleness Check: `runner_needs_build` comparing `.go`/`go.mod` mtimes vs `$BIN`. | || [B.0] ITEM_1    ||
# || | - [B.2]    [MIN/REQ] <Triangle> Atomic Rebuild : `runner_build_cached` writing to `$CACHE_ROOT` & `mv -f` swap.  | || [B.0] ITEM_2    ||
# || | - [B.3]    [MIN/REQ] {Circle}   Tri-Aud/Seal   : Everyday + Intermediate + Senior/CPI-SI WHY & `@body_contract`. | || [B.0] ITEM_3    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
# || +---[ B.1: [MIN/REQ] [Square] Source-Staleness Detection (`find -newer`) | Z=0 STALE ]-----------------------------+ || [MIN/REQ] B.1   ||
# || | DOC: WHAT - Returns `0` (rebuild needed) when `$BIN_PATH` is absent, forced, or older than any `.go`/`go.mod`.   | || [B.1] DOC_WHAT  ||
# || | DOC: WHY  - Keeps hot cached runs O(1) while guaranteeing source edits recompile automatically with zero drift.  | || [B.1] DOC_WHY   ||
# || | DOC: HOW  - Uses POSIX `find -newer` piped to `grep -E` + `head -n 1` (zero GNU-only `find -quit` extensions).   | || [B.1] DOC_HOW   ||
# || | ---[ B.1.1: Portable Source Staleness Probe (`runner_needs_build`) ]-------------------------------------------- | || [B.1.1] STALE   ||
# || | - - [ Group B.1.1.a: `runner_needs_build` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
# DOC: runner_needs_build probes whether external cache binary is absent, forced, or stale.                           # | || [B.1] DOC_NB1   ||
#   Parameters: none (compares $TOOL_ROOT .go/.mod mtimes against $BIN_PATH).                                         # | || [B.1] DOC_NB2   ||
#   Returns / Exit Codes: 0 when rebuild is required, 1 when cached binary is fresh.                                  # | || [B.1] DOC_NB3   ||
#   Invariants: Strictly Bash 3.2+ and POSIX find/grep/head; zero GNU-only flags.                                     # | || [B.1] DOC_NB4   ||
#   DAR: [W-LANG-0903 | Tryte5 245/0xF5 Await] triggers safe atomic cache refresh.                                    # | || [B.1] DOC_NB5   ||
runner_needs_build() {                                                                                                # | || [B.1] FN_NB     ||
    if [ ! -x "$BIN_PATH" ] || [ "${OMNI_RUNNER_REBUILD:-0}" = "1" ]; then                                            # | || [B.1] NB_IF     ||
        return 0                                                                                                      # | || [B.1] NB_YES1   ||
    fi                                                                                                                # | || [B.1] NB_FI1    ||
    local new_all newer_src                                                                                           # | || [B.1] NB_LOC    ||
    new_all="$(find "$TOOL_ROOT" -type f -newer "$BIN_PATH" -print 2>/dev/null || true)"                              # | || [B.1] NB_FIND   ||
    newer_src="$(printf '%s\n' "$new_all" | grep -E '\.(go|mod)$' | head -n 1 || true)"                               # | || [B.1] NB_GREP   ||
    [ -n "$newer_src" ]                                                                                               # | || [B.1] NB_RET    ||
}                                                                                                                     # | || [B.1] FN_NBE    ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
# || +---[ B.2: [MIN/REQ] <Triangle> Atomic External-Cache Compiler (`runner_build_cached`) | Z=0 BUILD ]---------------+ || [MIN/REQ] B.2   ||
# || | DOC: WHAT - Compiles `RUNNER_PKG` with `CGO_ENABLED=0` into `$BIN_PATH.tmp.$$` and atomically promotes it.       | || [B.2] DOC_WHAT  ||
# || | DOC: WHY  - Atomic `mv -f` prevents parallel hook/CLI invocations from reading a partially written executable.   | || [B.2] DOC_WHY   ||
# || | DOC: HOW  - Creates `$CACHE_ROOT` outside the repo, builds static binary, and swaps cleanly in one rename.       | || [B.2] DOC_HOW   ||
# || | ---[ B.2.1: Static Zero-Dep Go External Cache Builder (`runner_build_cached`) ]--------------------------------- | || [B.2.1] BUILD   ||
# || | - - [ Group B.2.1.a: `runner_build_cached` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
# DOC: runner_build_cached compiles RUNNER_PKG with CGO_ENABLED=0 and swaps atomically.                               # | || [B.2] DOC_BL1   ||
#   Parameters: none (builds $RUNNER_PKG from $TOOL_ROOT into $BIN_PATH.tmp.$$).                                      # | || [B.2] DOC_BL2   ||
#   Returns / Exit Codes: 0 on atomic mv swap, non-zero if go build fails.                                            # | || [B.2] DOC_BL3   ||
#   Invariants: Writes strictly inside external $CACHE_ROOT (zero_repo_bins=true).                                    # | || [B.2] DOC_BL4   ||
#   DAR: [E-LANG-0902 | Tryte5 244/0xF4 Rollback] on build or cache permission error.                                 # | || [B.2] DOC_BL5   ||
runner_build_cached() {                                                                                               # | || [B.2] FN_BLD    ||
    mkdir -p "$CACHE_ROOT"                                                                                            # | || [B.2] BLD_MK    ||
    local tmp_bin="$BIN_PATH.tmp.$$"                                                                                  # | || [B.2] BLD_TMP   ||
    (cd "$TOOL_ROOT" && CGO_ENABLED=0 go build -o "$tmp_bin" "$RUNNER_PKG")                                           # | || [B.2] BLD_GO    ||
    chmod +x "$tmp_bin"                                                                                               # | || [B.2] BLD_CHM   ||
    mv -f "$tmp_bin" "$BIN_PATH"                                                                                      # | || [B.2] BLD_MV    ||
}                                                                                                                     # | || [B.2] FN_BLDE   ||
# || +------------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
# ||   + - [ B.3: [MIN/REQ] {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - + || [MIN/REQ] B.3   ||
# ||   : For Everyday Builders: Rebuilds automatically only when source code changes, keeping every run quick.          : || [B.3] HUMAN     ||
# ||   : For Intermediate Developers: Combines portable `find -newer` staleness checks with `tmp.$$` -> `mv -f` swaps   : || [B.3] INTERMED  ||
# ||   :   so concurrent terminals never race on a half-written cache executable.                                       : || [B.3] INTERMED+ ||
# ||   : For Senior Engineers & CPI-SI Agents: Implements `shell_body.runner` (`zero_repo_bins=true`, `CGO_ENABLED=0`,  : || [B.3] ENGINE    ||
# ||   :   `zero_python=true`, `no_leak=true`) yielding to Block 4 toolchain & source-root self-audit.                  : || [B.3] ENGINE+   ||
# ||   : @body_contract class=shell_body.runner | archetype=operational | zero_repo_bins=true | zero_python=true        : || [B.3] CONTRACT  ||
# ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=template_schema | subsections=2 | groups=2           : || [B.3] CONTRACT+ ||
# ||   : External-cache runner helpers sealed inside 143+1 cols; yielding baton to Block 4 Runner Audit Bench.          : || [B.3] HANDOFF   ||
# ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [B.3] FLOOR     ||
# +=======================================================================================================================+===================+
